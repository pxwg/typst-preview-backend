import type { TypstMathRenderer } from "./mathRenderer/engine";
import type { TypstMathRenderStyle, TypstMathRenderResult } from "./mathRenderer/protocol";
import type { MathSyntaxAnalyzer, MathSyntaxNode } from "./mathSyntax/types";

export interface TypstPreviewRenderContext {
  cssColor: string;
  fontSizePx: number;
}

export interface MathPreviewReplacement {
  id: string;
  from: number;
  to: number;
  snippet: string;
  isBlock: boolean;
  contentHash: string;
  rendered: TypstMathRenderResult;
}

export interface MathPreviewDocumentResult {
  nodes: MathSyntaxNode[];
  replacements: MathPreviewReplacement[];
}

export interface MathPreviewDocumentRequest {
  source: string;
  context: TypstPreviewRenderContext;
}

export interface MathPreviewNodesRequest {
  nodes: MathSyntaxNode[];
  context: TypstPreviewRenderContext;
}

function cssColorToTypstColor(cssColor: string): string {
  const match = cssColor.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
  return match != null
    ? `rgb(${match[1]}, ${match[2]}, ${match[3]})`
    : "rgb(233, 213, 255)";
}

export function createTypstMathRenderStyle(
  context: TypstPreviewRenderContext,
  fonts: { textFont: string; mathFont: string },
): TypstMathRenderStyle {
  return {
    textFont: fonts.textFont,
    mathFont: fonts.mathFont,
    fontSizePt: Number((context.fontSizePx * 0.75).toFixed(3)),
    textColor: cssColorToTypstColor(context.cssColor),
  };
}

export class TypstMathPreviewModule {
  constructor(
    private readonly analyzer: MathSyntaxAnalyzer,
    private readonly renderer: TypstMathRenderer,
    private readonly fonts: { textFont: string; mathFont: string },
  ) {}

  async analyze(source: string): Promise<MathSyntaxNode[]> {
    return this.analyzer.analyze(source);
  }

  async renderNode(
    node: Pick<MathSyntaxNode, "snippet" | "isBlock">,
    context: TypstPreviewRenderContext,
  ): Promise<TypstMathRenderResult> {
    return this.renderer.render({
      snippet: node.snippet,
      isBlock: node.isBlock,
      style: createTypstMathRenderStyle(context, this.fonts),
    });
  }

  async renderReplacement(
    node: MathSyntaxNode,
    context: TypstPreviewRenderContext,
  ): Promise<MathPreviewReplacement> {
    return {
      ...node,
      rendered: await this.renderNode(node, context),
    };
  }

  async renderNodes(
    request: MathPreviewNodesRequest,
  ): Promise<MathPreviewReplacement[]> {
    return Promise.all(
      request.nodes.map((node) => this.renderReplacement(node, request.context)),
    );
  }

  async analyzeAndRender(
    request: MathPreviewDocumentRequest,
  ): Promise<MathPreviewDocumentResult> {
    const nodes = await this.analyzer.analyze(request.source);
    const replacements = await this.renderNodes({
      nodes,
      context: request.context,
    });

    return { nodes, replacements };
  }
}
