pub fn chunkify(s: &str) -> Vec<char> {
    s.split_whitespace()
        .collect::<String>()
        .chars()
        .collect()
}

pub fn is_hex_repr(s: &str) -> bool {
    s.chars().all(|x| "0123456789abcdefABCDEF ".contains(x))
}

pub fn is_all_in(s: &str, l: &[char]) -> bool {
    s.chars().all(|c| l.contains(&c))
}

/// Reads `input` as a file if such a path exists, otherwise uses the string's own bytes.
pub fn read_bytes(input: &str) -> anyhow::Result<Vec<u8>> {
    use anyhow::Context;
    let path = std::path::Path::new(input);
    if path.is_file() {
        std::fs::read(path).context("Failed to read file")
    } else {
        Ok(input.as_bytes().to_vec())
    }
}
