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

/// Non-UTF-8 stdin: the lossy string that was passed as the argument, plus the raw bytes.
static RAW_STDIN: std::sync::OnceLock<(String, Vec<u8>)> = std::sync::OnceLock::new();

/// Stores binary stdin and returns the lossy string to use as the CLI argument.
/// Byte-oriented commands get the original bytes back through `read_bytes`.
pub fn set_raw_stdin(bytes: Vec<u8>) -> String {
    let lossy = String::from_utf8_lossy(&bytes).into_owned();
    let _ = RAW_STDIN.set((lossy.clone(), bytes));
    lossy
}

/// Reads `input` as a file if such a path exists, otherwise uses the string's own bytes
/// (or the raw bytes, if `input` came from binary stdin).
pub fn read_bytes(input: &str) -> anyhow::Result<Vec<u8>> {
    use anyhow::Context;
    if let Some((lossy, raw)) = RAW_STDIN.get() {
        if lossy == input {
            return Ok(raw.clone());
        }
    }
    let path = std::path::Path::new(input);
    if path.is_file() {
        std::fs::read(path).context("Failed to read file")
    } else {
        Ok(input.as_bytes().to_vec())
    }
}
