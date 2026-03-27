# Architecture

## Goal

`typst-preview-backend` provides a unified preview backend for Typst editors.
It separates preview responsibilities into three independent layers:

- syntax analysis
- snippet rendering
- document replacement orchestration

## Layers

### 1. Rust Syntax Analysis

The Rust crate in `crates/typst-math-core` owns Typst-aware parsing concerns.

Primary outputs:

- math node ranges
- block/inline mode
- snippet source
- stable content hashes

This layer should stay independent from any concrete editor UI.

### 2. TypeScript Rendering

The TS renderer in `src/mathRenderer` owns:

- `typst.ts` initialization
- worker lifecycle
- single-snippet SVG compilation
- width / height / baseline extraction

This layer should not know about document transactions or editor decorations.

### 3. Preview Composition

`src/mathPreviewModule.ts` combines analyzed nodes with rendered SVG output to
produce a stable replacement model:

- input: document text + render context
- output: syntax nodes + structured preview replacements

This is the portability boundary intended for downstream editor adapters.

## Host Responsibilities

A host application is expected to provide:

- a concrete `MathSyntaxAnalyzer`
- a concrete environment for worker bundling
- editor-specific replacement or widget logic
- optional host-side caching and scheduling policy

## Non-Goals

This repository does not currently aim to provide:

- a complete editor plugin
- a Tauri app
- a CodeMirror-specific adapter package
- end-user document export orchestration

Those belong in host applications or separate adapter packages.
