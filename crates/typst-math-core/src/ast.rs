use typst_syntax::{parse, LinkedNode, SyntaxKind};

use crate::{hash_snippet, MathSpan};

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

pub fn parse_math_spans(source: &str) -> Vec<MathSpan> {
    let syntax = parse(source);
    let root = LinkedNode::new(&syntax);

    let mut nodes = Vec::new();
    extract_equations(&root, source, &mut nodes);
    nodes.sort_by_key(|n| n.from);
    nodes
}

#[cfg(test)]
mod tests {
    use super::parse_math_spans;

    #[test]
    fn parses_inline_and_block_equations() {
        let nodes = parse_math_spans("Inline $x$ and\n$\ny = z\n$\n");
        assert_eq!(nodes.len(), 2);
        assert!(!nodes[0].is_block);
        assert!(nodes[1].is_block);
    }
}
