use typst_syntax::{parse, LinkedNode, SyntaxKind};

use crate::{hash_snippet, MathSpan, TextSpan};

fn byte_to_utf16_offset(source: &str, byte_offset: usize) -> usize {
    source[..byte_offset].encode_utf16().count()
}

fn detect_is_block(snippet: &str) -> bool {
    if snippet.contains('\n') {
        return true;
    }

    if snippet.len() >= 2 && snippet.starts_with('$') && snippet.ends_with('$') {
        let inner = &snippet[1..snippet.len() - 1];
        if inner.starts_with(char::is_whitespace) && inner.ends_with(char::is_whitespace) {
            return true;
        }
    }

    false
}

fn extract_equations(node: &LinkedNode, source: &str, out: &mut Vec<MathSpan>) {
    if node.kind() == SyntaxKind::Equation {
        let start_byte = node.offset();
        let end_byte = start_byte + node.len();

        if start_byte <= end_byte && end_byte <= source.len() {
            let snippet = source[start_byte..end_byte].to_string();
            let is_block = detect_is_block(&snippet);

            out.push(MathSpan {
                range_id: format!("eq:{}:{}", start_byte, end_byte),
                node_type: "equation".to_string(),
                from: byte_to_utf16_offset(source, start_byte),
                to: byte_to_utf16_offset(source, end_byte),
                snippet: snippet.clone(),
                is_block,
                content_hash: hash_snippet(&snippet),
            });
        }
        return;
    }

    for child in node.children() {
        extract_equations(&child, source, out);
    }
}

fn nearest_mode_kind(node: &LinkedNode) -> Option<SyntaxKind> {
    let mut current = Some(node.clone());
    while let Some(linked) = current {
        match linked.kind() {
            SyntaxKind::Markup | SyntaxKind::Code | SyntaxKind::Math | SyntaxKind::Raw => {
                return Some(linked.kind());
            }
            _ => current = linked.parent().cloned(),
        }
    }
    None
}

fn is_body_leaf(node: &LinkedNode) -> bool {
    if nearest_mode_kind(node) != Some(SyntaxKind::Markup) {
        return false;
    }

    matches!(
        node.kind(),
        SyntaxKind::Text
            | SyntaxKind::Space
            | SyntaxKind::Parbreak
            | SyntaxKind::SmartQuote
            | SyntaxKind::Escape
            | SyntaxKind::Shorthand
            | SyntaxKind::Link
    )
}

fn push_text_span(source: &str, start_byte: usize, end_byte: usize, out: &mut Vec<TextSpan>) {
    if start_byte >= end_byte || end_byte > source.len() {
        return;
    }

    let span = TextSpan {
        from: byte_to_utf16_offset(source, start_byte),
        to: byte_to_utf16_offset(source, end_byte),
    };

    if let Some(prev) = out.last_mut() {
        if prev.to >= span.from {
            prev.to = prev.to.max(span.to);
            return;
        }
    }

    out.push(span);
}

fn extract_body_text(node: &LinkedNode, source: &str, out: &mut Vec<TextSpan>) {
    let mut children = node.children();
    if children.next().is_none() {
        if is_body_leaf(node) {
            let start_byte = node.offset();
            let end_byte = start_byte + node.len();
            push_text_span(source, start_byte, end_byte, out);
        }
        return;
    }

    for child in node.children() {
        extract_body_text(&child, source, out);
    }
}

pub fn parse_math_spans(source: &str) -> Vec<MathSpan> {
    let syntax = parse(source);
    let root = LinkedNode::new(&syntax);

    let mut nodes = Vec::new();
    extract_equations(&root, source, &mut nodes);
    nodes.sort_by_key(|n| n.from);
    nodes
}

pub fn parse_body_text_spans(source: &str) -> Vec<TextSpan> {
    let syntax = parse(source);
    let root = LinkedNode::new(&syntax);

    let mut nodes = Vec::new();
    extract_body_text(&root, source, &mut nodes);
    nodes
}

#[cfg(test)]
mod tests {
    use super::{parse_body_text_spans, parse_math_spans};

    fn utf16_to_byte_offset(source: &str, utf16_offset: usize) -> usize {
        let mut seen = 0;
        for (byte_idx, ch) in source.char_indices() {
            if seen >= utf16_offset {
                return byte_idx;
            }
            seen += ch.len_utf16();
        }
        source.len()
    }

    #[test]
    fn parses_inline_and_block_equations() {
        let nodes = parse_math_spans("Inline $x$ and\n$\ny = z\n$\n");
        assert_eq!(nodes.len(), 2);
        assert!(!nodes[0].is_block);
        assert!(nodes[1].is_block);
    }

    #[test]
    fn extracts_body_text_from_markup_and_content_blocks() {
        let source = "Hello #emph[world] and #box[more]. `raw` $x$";
        let spans = parse_body_text_spans(source);
        let combined = spans
            .iter()
            .map(|span| {
                let start = utf16_to_byte_offset(source, span.from);
                let end = utf16_to_byte_offset(source, span.to);
                source[start..end].to_string()
            })
            .collect::<Vec<_>>()
            .join("");
        assert!(combined.contains("Hello"));
        assert!(combined.contains("world"));
        assert!(combined.contains("more"));
        assert!(!combined.contains("raw"));
        assert!(!combined.contains("$x$"));
    }
}
