use typst::{
    comemo,
    diag::{FileError, FileResult, SourceDiagnostic},
    foundations::{Bytes, Datetime},
    layout::PagedDocument,
    syntax::{FileId, Source},
    text::{Font, FontBook},
    utils::LazyHash,
    Library, LibraryExt, World,
};
use typst_kit::fonts::FontSearcher;

use crate::{
    metrics::extract_rendered_math, DisplayMode, RenderError, RenderMathInput, RenderStyle,
    RenderedMath, RenderedMathBatchItem,
};

static PREAMBLE: &str = include_str!("preamble.typ");

// Maximum number of concurrent Typst compilations. Each compile holds a
// compiled document in memory; too many in flight causes memory exhaustion.
const MAX_CONCURRENT_RENDERS: usize = 4;

struct FontResources {
    book: FontBook,
    fonts: Vec<Font>,
}

static FONT_RESOURCES: std::sync::LazyLock<FontResources> = std::sync::LazyLock::new(|| {
    let mut searcher = FontSearcher::new();
    let fonts = searcher.search();
    let book = fonts.book.clone();
    let loaded_fonts = fonts
        .fonts
        .into_iter()
        .filter_map(|slot| slot.get())
        .collect();

    FontResources {
        book,
        fonts: loaded_fonts,
    }
});

// Library::default() allocates hundreds of MB for Typst's built-in functions
// and types. Sharing a single instance across all render calls is safe because
// the Library is read-only after construction.
static TYPST_LIBRARY: std::sync::LazyLock<LazyHash<Library>> =
    std::sync::LazyLock::new(|| LazyHash::new(Library::default()));

// FontBook is also read-only after construction; no need to clone per call.
static TYPST_FONT_BOOK: std::sync::LazyLock<LazyHash<FontBook>> =
    std::sync::LazyLock::new(|| LazyHash::new(FONT_RESOURCES.book.clone()));

// Counting semaphore implemented with Mutex + Condvar so we don't need an
// extra dependency. Limits the number of simultaneous Typst compiles.
static RENDER_SEMAPHORE: std::sync::LazyLock<(std::sync::Mutex<usize>, std::sync::Condvar)> =
    std::sync::LazyLock::new(|| (std::sync::Mutex::new(MAX_CONCURRENT_RENDERS), std::sync::Condvar::new()));

struct RenderPermit;

impl RenderPermit {
    fn acquire() -> Self {
        let (lock, cvar) = &*RENDER_SEMAPHORE;
        let mut count = lock.lock().unwrap();
        while *count == 0 {
            count = cvar.wait(count).unwrap();
        }
        *count -= 1;
        RenderPermit
    }
}

impl Drop for RenderPermit {
    fn drop(&mut self) {
        let (lock, cvar) = &*RENDER_SEMAPHORE;
        let mut count = lock.lock().unwrap();
        *count += 1;
        cvar.notify_one();
    }
}

struct TypstCacheGuard;

impl TypstCacheGuard {
    fn new() -> Self {
        Self
    }
}

impl Drop for TypstCacheGuard {
    fn drop(&mut self) {
        // Typst uses global comemo caches for incremental compilation.
        // In this app we render many short-lived math snippets and do not
        // benefit enough from cross-request memoization to justify multi-GB
        // retained heap growth, so clear the global cache after each request.
        comemo::evict(0);
    }
}

struct MathWorld {
    source: Source,
}

impl MathWorld {
    fn new(main_content: String) -> Self {
        Self {
            source: Source::detached(main_content),
        }
    }
}

impl World for MathWorld {
    fn library(&self) -> &LazyHash<Library> {
        &TYPST_LIBRARY
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &TYPST_FONT_BOOK
    }

    fn main(&self) -> FileId {
        self.source.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.source.id() {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound(id.vpath().as_rootless_path().to_path_buf()))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(
            id.vpath().as_rootless_path().to_path_buf(),
        ))
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONT_RESOURCES.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        None
    }
}

fn escape_typst_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn render_body(snippet: &str, display_mode: DisplayMode) -> String {
    match display_mode {
        DisplayMode::Inline => format!("#shift-inline-math({snippet})"),
        DisplayMode::Block => snippet.to_string(),
    }
}

fn build_typst_batch_source(items: &[RenderMathInput], style: &RenderStyle) -> String {
    let escaped_text_font = escape_typst_string(&style.text_font);
    let escaped_math_font = escape_typst_string(&style.math_font);
    let mut source = format!(
        "{PREAMBLE}\n#set text(font: \"{escaped_text_font}\", size: {font_size}pt, fill: {text_color})\n#show math.equation: set text(font: \"{escaped_math_font}\", size: {font_size}pt)\n",
        font_size = style.font_size_pt,
        text_color = style.text_color,
    );

    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            source.push_str("#pagebreak(weak: false)\n");
        }
        source.push_str(&render_body(&item.snippet, item.display_mode));
        source.push('\n');
    }

    source
}

fn compile_document(world: &MathWorld) -> Result<PagedDocument, RenderError> {
    typst::compile::<PagedDocument>(world)
        .output
        .map_err(|diagnostics| RenderError::Typst(diagnostics_to_string(&diagnostics)))
}

fn diagnostics_to_string(diagnostics: &[SourceDiagnostic]) -> String {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn render_math(
    snippet: &str,
    display_mode: DisplayMode,
    style: &RenderStyle,
) -> Result<RenderedMath, RenderError> {
    let rendered = render_math_batch(
        &[RenderMathInput {
            id: "single".to_string(),
            snippet: snippet.to_string(),
            display_mode,
        }],
        style,
    )?;

    rendered
        .into_iter()
        .next()
        .map(RenderedMathBatchItem::into_rendered)
        .ok_or_else(|| RenderError::Typst("Typst render produced no pages".to_string()))
}

pub fn render_math_batch(
    items: &[RenderMathInput],
    style: &RenderStyle,
) -> Result<Vec<RenderedMathBatchItem>, RenderError> {
    if items.is_empty() {
        return Ok(Vec::new());
    }

    let _permit = RenderPermit::acquire();
    let _cache_guard = TypstCacheGuard::new();

    let world = MathWorld::new(build_typst_batch_source(items, style));
    let document = compile_document(&world)?;

    if document.pages.len() != items.len() {
        return Err(RenderError::Typst(format!(
            "Typst render produced {} pages for {} formulas",
            document.pages.len(),
            items.len()
        )));
    }

    items
        .iter()
        .zip(document.pages.iter())
        .map(|(item, page)| {
            let svg = typst_svg::svg(page);
            let rendered = extract_rendered_math(svg)?;
            Ok(RenderedMathBatchItem::from_rendered(
                item.id.clone(),
                rendered,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{render_math, render_math_batch};
    use crate::{DisplayMode, RenderMathInput, RenderStyle};

    fn style() -> RenderStyle {
        RenderStyle {
            text_font: "Source Serif 4".to_string(),
            math_font: "Libertinus Math".to_string(),
            font_size_pt: 13.0,
            text_color: "rgb(214, 222, 235)".to_string(),
        }
    }

    #[test]
    fn renders_inline_math_with_baseline() {
        let rendered = render_math("$x^2$", DisplayMode::Inline, &style()).unwrap();
        assert!(rendered.svg.contains("<svg"));
        assert!(rendered.width_pt > 0.0);
        assert!(rendered.height_pt > 0.0);
        assert!(rendered.baseline_shift_em.is_some());
        assert!(!rendered.svg.contains("#ffffff"));
    }

    #[test]
    fn renders_block_math_without_baseline_marker() {
        let rendered = render_math("$ a = b $", DisplayMode::Block, &style()).unwrap();
        assert!(rendered.svg.contains("<svg"));
        assert!(rendered.width_pt > 0.0);
        assert!(rendered.height_pt > 0.0);
        assert!(!rendered.svg.contains("yshift:"));
        assert!(!rendered.svg.contains("#ffffff"));
    }

    #[test]
    fn renders_multiple_formulas_in_one_document() {
        let rendered = render_math_batch(
            &[
                RenderMathInput {
                    id: "inline".to_string(),
                    snippet: "$x^2$".to_string(),
                    display_mode: DisplayMode::Inline,
                },
                RenderMathInput {
                    id: "block".to_string(),
                    snippet: "$ a = b $".to_string(),
                    display_mode: DisplayMode::Block,
                },
            ],
            &style(),
        )
        .unwrap();

        assert_eq!(rendered.len(), 2);
        assert_eq!(rendered[0].id, "inline");
        assert_eq!(rendered[1].id, "block");
        assert!(rendered[0].baseline_shift_em.is_some());
        assert!(rendered[1].baseline_shift_em.is_none());
        assert!(rendered.iter().all(|item| item.svg.contains("<svg")));
    }
}
