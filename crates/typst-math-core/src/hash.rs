/// FNV-1a 32-bit hash over UTF-16 code units, matching the JS `hashString`.
pub fn hash_snippet(snippet: &str) -> String {
    let mut hash: u32 = 2166136261;
    for code_unit in snippet.encode_utf16() {
        hash ^= code_unit as u32;
        hash = hash.wrapping_mul(16777619);
    }
    format!("{:x}", hash)
}

#[cfg(test)]
mod tests {
    use super::hash_snippet;

    #[test]
    fn hash_matches_js_fnv1a() {
        assert_eq!(hash_snippet("$x$"), "e028466f");
        assert_eq!(hash_snippet("$ x $"), "bd6ab47");
        assert_eq!(hash_snippet("$\\alpha + \\beta$"), "6d3cad74");
        assert_eq!(hash_snippet(""), "811c9dc5");
    }
}
