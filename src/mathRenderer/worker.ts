import { $typst } from "@myriaddreamin/typst.ts";
import compilerWasmUrl from "@myriaddreamin/typst-ts-web-compiler/pkg/typst_ts_web_compiler_bg.wasm?url";
import rendererWasmUrl from "@myriaddreamin/typst-ts-renderer/pkg/typst_ts_renderer_bg.wasm?url";

import type {
  TypstMathRenderRequest,
  TypstMathRenderResult,
  TypstMathWorkerRequestMessage,
  TypstMathWorkerResponseMessage,
} from "./protocol";

const TYPST_PREAMBLE = `
#set page(width: auto, height: auto, margin: 0pt, fill: none)

#let math-bot-label = label("_math_bot_")
#let math-ref-bot-label = label("_math_ref_bot_")

#let y-shifts = state("y-shifts", ())
#let inline-math-count = counter("inline-math-count")

#let shift-inline-math(body) = context {
  let formula-cnt = inline-math-count.get().first()
  inline-math-count.step()
  let wrapper = text.with(top-edge: "bounds", bottom-edge: "bounds")

  let content = wrapper(
    math.attach(math.limits(body.body), b: pad([#none#math-bot-label], -1em))
      + sym.wj
      + math.attach(math.limits([#none]), b: pad([#none#math-ref-bot-label], -1em))
  )

  let shift-val = calc.round(y-shifts.final().at(formula-cnt, default: 0pt) / text.size, digits: 3)

  content + link("yshift:" + str(shift-val))[#box(width: 0pt, height: 0pt)]
}

#let math-export-template(doc) = {
  doc
  context {
    let math-bots = query(math-bot-label)
    let math-ref-bots = query(math-ref-bot-label)
    if math-bots.len() == inline-math-count.get().first() {
      let new-y-shifts = math-bots
        .zip(math-ref-bots, exact: true)
        .map(pair => {
          let (math-bot, math-ref-bot) = pair
          return math-bot.location().position().y - math-ref-bot.location().position().y
        })
      y-shifts.update(old => new-y-shifts)
    }
  }
}

#show: math-export-template
`;

const SVG_TAG_RE = /<svg\b([^>]*)>/i;
const DIMENSION_RE = (attr: "width" | "height") =>
  new RegExp(`\\s${attr}="([0-9.]+)(?:pt)?"`, "i");
const BASELINE_RE = /href="yshift:([0-9.\-]+)"/i;
const BASELINE_ANCHOR_RE = /<a[^>]*href="yshift:[^"]*"[^>]*>[\s\S]*?<\/a>/gi;

let initPromise: Promise<void> | null = null;

function escapeTypstString(value: string): string {
  return value.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
}

async function ensureTypstInitialized(): Promise<void> {
  if (initPromise != null) {
    return initPromise;
  }

  initPromise = (async () => {
    $typst.setCompilerInitOptions({ getModule: () => compilerWasmUrl });
    $typst.setRendererInitOptions({ getModule: () => rendererWasmUrl });
    await $typst.svg({ mainContent: " " });
  })();

  return initPromise;
}

function extractSvgDimension(svgTag: string, attr: "width" | "height"): number {
  const match = svgTag.match(DIMENSION_RE(attr));
  if (match == null) {
    throw new Error(`missing SVG ${attr}`);
  }

  const value = Number.parseFloat(match[1]);
  if (!Number.isFinite(value)) {
    throw new Error(`invalid SVG ${attr}`);
  }

  return value;
}

function addSvgEmSizing(svg: string, fontSizePt: number): string {
  if (fontSizePt <= 0) return svg;

  const svgTagMatch = svg.match(SVG_TAG_RE);
  if (svgTagMatch == null) return svg;

  const svgTag = svgTagMatch[0];
  const widthPt = extractSvgDimension(svgTag, "width");
  const heightPt = extractSvgDimension(svgTag, "height");
  const widthEm = Number((widthPt / fontSizePt).toFixed(6));
  const heightEm = Number((heightPt / fontSizePt).toFixed(6));

  return svg.replace(/<svg\b([^>]*)>/i, (fullMatch, attrs: string) => {
    const styleMatch = attrs.match(/\sstyle="([^"]*)"/i);
    const nextStyle = styleMatch
      ? `${styleMatch[1].trim().replace(/;?$/, ";")} width: ${widthEm}em; height: ${heightEm}em;`
      : `width: ${widthEm}em; height: ${heightEm}em;`;

    if (styleMatch) {
      return fullMatch.replace(styleMatch[0], ` style="${nextStyle}"`);
    }

    return `<svg${attrs} style="${nextStyle}">`;
  });
}

function extractRenderedMath(
  svg: string,
  fontSizePt: number,
): TypstMathRenderResult {
  const svgTagMatch = svg.match(SVG_TAG_RE);
  if (svgTagMatch == null) {
    throw new Error("missing SVG root element");
  }

  const svgTag = svgTagMatch[0];
  const widthPt = extractSvgDimension(svgTag, "width");
  const heightPt = extractSvgDimension(svgTag, "height");
  const baselineShiftEm = svg.match(BASELINE_RE)?.[1];
  const cleanedSvg = addSvgEmSizing(
    svg.replace(BASELINE_ANCHOR_RE, ""),
    fontSizePt,
  );

  return {
    svg: cleanedSvg,
    widthPt,
    heightPt,
    baselineShiftEm:
      baselineShiftEm == null ? undefined : Number.parseFloat(baselineShiftEm),
  };
}

function buildTypstSource(request: TypstMathRenderRequest): string {
  const { snippet, isBlock, style } = request;
  const body = isBlock ? snippet : `#shift-inline-math(${snippet})`;

  return [
    TYPST_PREAMBLE.trim(),
    `#set text(font: "${escapeTypstString(style.textFont)}", size: ${style.fontSizePt}pt, fill: ${style.textColor})`,
    `#show math.equation: set text(font: "${escapeTypstString(style.mathFont)}", size: ${style.fontSizePt}pt)`,
    body,
    "",
  ].join("\n");
}

async function renderMath(
  request: TypstMathRenderRequest,
): Promise<TypstMathRenderResult> {
  await ensureTypstInitialized();
  const svg = await $typst.svg({
    mainContent: buildTypstSource(request),
  });
  return extractRenderedMath(svg, request.style.fontSizePt);
}

self.onmessage = async (
  event: MessageEvent<TypstMathWorkerRequestMessage>,
) => {
  const message = event.data;
  if (message.type !== "render") {
    return;
  }

  let response: TypstMathWorkerResponseMessage;

  try {
    const result = await renderMath(message.request);
    response = {
      id: message.id,
      type: "success",
      result,
    };
  } catch (error) {
    response = {
      id: message.id,
      type: "error",
      error: error instanceof Error ? error.message : "Render error",
    };
  }

  self.postMessage(response);
};
