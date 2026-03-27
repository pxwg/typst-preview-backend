# typst-preview-backend

Reusable Typst preview backend for editor integrations.

This repository is editor-agnostic. It is meant to provide the backend pieces
needed by any Typst editor preview implementation:

- Rust syntax analysis for Typst math nodes
- TypeScript rendering based on `typst.ts`
- A document-level orchestration layer that turns source text into structured
  replacements with `svg + metrics`

<div align="center">
  <img width="562" height="556" alt="Exampele" src="https://github.com/user-attachments/assets/e9ffbcdf-2044-44a3-80e9-b485e1515688" />
  <br />
  <p>Exampele: Use this backend in CodeMirror6</p>
</div>

The intended split is:

- this module owns parsing contracts, render contracts, and SVG production
- host applications own platform adapters such as Tauri or Electron
- editor adapters own render timing, viewport policy, and widget lifecycle

## Responsibilities

`typst-preview-backend` is responsible for:

- finding math nodes and their source ranges
- compiling individual math snippets to SVG
- returning width, height, and baseline metadata
- exposing stable document-level replacement records
- exposing both syntax-only and syntax-plus-render interfaces

`typst-preview-backend` is not responsible for:

- CodeMirror- or Monaco-specific view state
- DOM patching or widget lifecycle
- application-specific caching policy outside render orchestration
- Tauri command registration and host process lifecycle
- deciding when a specific editor should re-render a node

## Repository Layout

`src/mathSyntax`
- editor-agnostic TypeScript syntax node contracts

`src/mathRenderer`
- `typst.ts` worker-based SVG renderer and render protocol

`src/mathPreviewModule.ts`
- the composition layer that combines syntax analysis and rendering into
  editor-consumable replacements

`crates/typst-math-core`
- Rust crate for Typst math AST extraction and shared render utilities

## Core API

The main TypeScript entry points are:

- `TypstMathPreviewModule`
- `createTypstMathRenderStyle`
- `TypstPreviewRenderContext`
- `MathSyntaxNode`
- `MathPreviewReplacement`
- `MathSyntaxAnalyzer`
- `TypstMathRenderer`

Typical integration shape:

```ts
import {
  TypstMathPreviewModule,
  createTypstMathRenderStyle,
  getTypstMathRenderer,
} from "typst-preview-backend";

const module = new TypstMathPreviewModule(analyzer, getTypstMathRenderer(), {
  textFont: "Source Serif 4",
  mathFont: "Libertinus Math",
});

const result = await module.analyzeAndRender({
  source,
  context: {
    cssColor: "rgb(214, 222, 235)",
    fontSizePx: 13,
  },
});
```

Each replacement contains:

- `from`
- `to`
- `snippet`
- `isBlock`
- `contentHash`
- `rendered.svg`
- `rendered.widthPt`
- `rendered.heightPt`
- `rendered.baselineShiftEm`

An editor adapter can then decide how those replacements are mounted.

## Interface Levels

The module intentionally exposes two backend levels.

### 1. Syntax-first

Use this when the host or editor wants to control timing and scheduling.

```ts
const nodes = await module.analyze(source);
const replacements = await module.renderNodes({ nodes, context });
```

This is the recommended path for editors that want viewport-aware rendering or
their own dirty-node policy.

### 2. Direct replacements

Use this when the host wants a single backend call that returns fully rendered
replacements.

```ts
const { nodes, replacements } = await module.analyzeAndRender({
  source,
  context,
});
```

This is useful for simpler integrations and non-editor preview surfaces.

## Scheduling Policy

`typst-preview-backend` does not decide when an editor should render.

That decision belongs to the host or editor adapter, because it depends on:

- viewport visibility
- cursor and selection state
- widget lifecycle
- platform-specific performance policy

The backend is intentionally focused on returning:

- syntax nodes with `from` / `to`
- rendered SVG plus metrics

An editor framework should use that data to mount and update its own preview
objects.

## Rust Crate

The Rust crate lives at
[crates/typst-math-core](./crates/typst-math-core/Cargo.toml).

It currently provides:

- Typst math span extraction from source
- shared hashing and metric utilities
- render helpers for Rust-side export flows

This crate is intended to be embedded by host applications that want a native
Typst parser / analyzer while keeping rendering and editor integration layered
separately.

## Development

Install frontend dependencies in the host application that consumes this module.

Useful checks from a parent workspace:

```bash
pnpm exec tsc --noEmit
pnpm build
cargo test --manifest-path modules/typst-preview-backend/crates/typst-math-core/Cargo.toml
```

## Design Notes

This module is designed so that host editors only need to:

1. provide document text and styling context
2. receive replacement ranges plus structured SVG output
3. apply those replacements in their own rendering layer

That keeps the preview backend portable across editors and host shells.
