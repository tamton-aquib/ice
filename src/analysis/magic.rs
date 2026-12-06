//! `magic`: try every decoder on the input (recursively), score the results
//! for readability, and print the most plausible decodings with the path taken.

use crate::ciphers::{caesar, morse, xor::english_score};
use crate::utils::color;
use anyhow::Result;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

const MAX_DEPTH: usize = 5;
const MAX_NODES: usize = 400;
const TOP_N: usize = 5;

static FLAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b[a-z0-9_]+\{[^}\n]{2,200}\}").unwrap());

const COMMON_WORDS: &[&str] = &[
    "the", "and", "is", "of", "to", "in", "it", "you", "that", "this", "for", "flag", "ctf",
    "are", "was", "with", "on", "be", "have", "not", "hello", "world", "a", "i", "secret",
    "password", "key", "here", "your", "but", "from", "by", "at", "or", "we", "can", "all",
    "will", "one", "what", "there", "my", "so", "if", "an", "as", "do", "he", "she", "they",
    "his", "her", "me", "no", "yes", "up", "out", "about", "who", "get", "which", "go", "when",
    "make", "know", "time", "just", "see", "now", "like", "over", "quick", "brown", "fox",
    "jumps", "lazy", "dog", "message", "code", "answer", "test", "welcome", "congrats",
];

/// Strict decoders: each returns `None` unless the input really looks like that encoding.
fn decode_steps(s: &str) -> Vec<(&'static str, Vec<u8>)> {
    let mut out = Vec::new();
    let t = s.trim();
    if t.is_empty() {
        return out;
    }
    let compact: String = t.split_whitespace().collect();

    // base64 (standard and url-safe, with or without padding)
    if compact.len() >= 4
        && compact
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '-' | '_' | '='))
    {
        for engine in [&STANDARD, &STANDARD_NO_PAD, &URL_SAFE, &URL_SAFE_NO_PAD] {
            if let Ok(b) = engine.decode(&compact) {
                out.push(("b64", b));
                break;
            }
        }
    }

    // base32
    if compact.len() >= 8
        && compact
            .chars()
            .all(|c| matches!(c, 'A'..='Z' | '2'..='7' | '='))
    {
        let padded = compact.len().is_multiple_of(8);
        if let Some(b) = base32::decode(base32::Alphabet::RFC4648 { padding: padded }, &compact) {
            out.push(("b32", b));
        }
    }

    // base58
    if compact.len() >= 4
        && compact
            .chars()
            .all(|c| c.is_ascii_alphanumeric() && !matches!(c, '0' | 'O' | 'I' | 'l'))
    {
        if let Ok(b) = bs58::decode(&compact).into_vec() {
            out.push(("b58", b));
        }
    }

    // base45
    if t.len() >= 3
        && t.chars().all(|c| {
            matches!(c, '0'..='9' | 'A'..='Z' | ' ' | '$' | '%' | '*' | '+' | '-' | '.' | '/' | ':')
        })
    {
        if let Ok(b) = base45::decode(t) {
            out.push(("b45", b));
        }
    }

    // base85 (Adobe <~ ~> framing)
    if t.starts_with("<~") && t.ends_with("~>") && t.len() >= 4 {
        if let Ok(s) = crate::base::base::b85(t) {
            out.push(("b85", s.into_bytes()));
        }
    }

    // hex, optional 0x / \x / separators
    let hex_clean: String = t
        .replace("0x", "")
        .replace("\\x", "")
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, ':' | ','))
        .collect();
    if hex_clean.len() >= 2
        && hex_clean.len().is_multiple_of(2)
        && hex_clean.chars().all(|c| c.is_ascii_hexdigit())
    {
        if let Ok(b) = hex::decode(&hex_clean) {
            out.push(("hex", b));
        }
    }

    // binary
    if compact.len() >= 8
        && compact.len().is_multiple_of(8)
        && compact.chars().all(|c| c == '0' || c == '1')
    {
        let bytes: Option<Vec<u8>> = compact
            .as_bytes()
            .chunks(8)
            .map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 2).ok())
            .collect();
        if let Some(b) = bytes {
            out.push(("binary", b));
        }
    }

    // whitespace separated octal / decimal byte values
    let tokens: Vec<&str> = t.split(|c: char| c.is_whitespace() || c == ',').filter(|x| !x.is_empty()).collect();
    if tokens.len() >= 2 {
        if tokens
            .iter()
            .all(|x| x.len() <= 3 && x.chars().all(|c| ('0'..='7').contains(&c)))
        {
            let b: Option<Vec<u8>> = tokens.iter().map(|x| u8::from_str_radix(x, 8).ok()).collect();
            if let Some(b) = b {
                out.push(("octal", b));
            }
        }
        if tokens.iter().all(|x| x.len() <= 3 && x.chars().all(|c| c.is_ascii_digit())) {
            let b: Option<Vec<u8>> = tokens.iter().map(|x| x.parse::<u8>().ok()).collect();
            if let Some(b) = b {
                out.push(("decimal", b));
            }
        }
    }

    // url encoding
    if t.contains('%') {
        if let Ok(d) = urlencoding::decode(t) {
            if d != t {
                out.push(("urld", d.into_owned().into_bytes()));
            }
        }
    }

    // morse
    if t.chars().all(|c| matches!(c, '.' | '-' | '_' | ' ' | '/'))
        && t.chars().any(|c| matches!(c, '.' | '-' | '_'))
    {
        out.push(("morse", morse::morse_decode(&t.replace('-', "_")).into_bytes()));
    }

    out
}

fn atbash(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => (b'z' - (c as u8 - b'a')) as char,
            'A'..='Z' => (b'Z' - (c as u8 - b'A')) as char,
            _ => c,
        })
        .collect()
}

fn shift(s: &str, n: u8) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + n) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + n) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}

/// Text ciphers that always "succeed"; applied only as the final step.
fn leaf_steps(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if s.chars().any(|c| c.is_ascii_alphabetic()) {
        let best = (1..26u8)
            .map(|n| (n, shift(s, n)))
            .max_by(|a, b| {
                score(a.1.as_bytes())
                    .unwrap_or(f64::MIN)
                    .total_cmp(&score(b.1.as_bytes()).unwrap_or(f64::MIN))
            });
        if let Some((n, text)) = best {
            let name = if n == 13 { "rot13".to_string() } else { format!("caesar(+{})", n) };
            out.push((name, text));
        }
        out.push(("atbash".to_string(), atbash(s)));
    }
    out.push(("rot47".to_string(), caesar::rot47(s)));
    out.push(("reverse".to_string(), s.chars().rev().collect()));
    out
}

/// Readability score, or `None` if the bytes are not printable text.
fn score(bytes: &[u8]) -> Option<f64> {
    let text = std::str::from_utf8(bytes).ok()?;
    if text.trim().is_empty() {
        return None;
    }
    let printable = bytes
        .iter()
        .filter(|&&b| b.is_ascii_graphic() || matches!(b, b' ' | b'\n' | b'\r' | b'\t'))
        .count() as f64
        / bytes.len() as f64;
    if printable < 0.95 {
        return None;
    }
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
        .collect();
    let word_hits = if words.is_empty() {
        0.0
    } else {
        words.iter().filter(|w| COMMON_WORDS.contains(&w.as_str())).count() as f64
            / words.len() as f64
    };
    let flag_bonus = match FLAG_RE.find(text) {
        Some(m) => {
            let prefix = m.as_str().split('{').next().unwrap_or("").to_ascii_lowercase();
            let known = FLAG_PREFIXES.iter().any(|p| prefix.ends_with(p));
            if known {
                15.0
            } else if m.as_str().len() * 2 >= text.trim().len() {
                10.0
            } else {
                0.0
            }
        }
        None => 0.0,
    };
    Some(english_score(bytes) + word_hits * 8.0 + flag_bonus)
}

const FLAG_PREFIXES: &[&str] = &["flag", "ctf", "htb", "thm", "key", "picoctf", "ductf"];

/// Leaf ciphers always produce output, so they must earn their place with
/// dictionary words or a flag, and they pay a small penalty per step.
const LEAF_MIN_SCORE: f64 = 8.0;
const LEAF_PENALTY: f64 = 1.0;

fn is_printable_text(bytes: &[u8]) -> Option<String> {
    score(bytes)?;
    std::str::from_utf8(bytes).ok().map(str::to_string)
}

pub fn magic(input: &str) -> Result<String> {
    let input = input.trim();
    let root_score = score(input.as_bytes()).unwrap_or(f64::MIN);

    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(input.to_string());
    // (path, text, depth)
    let mut queue: Vec<(Vec<String>, String, usize)> = vec![(Vec::new(), input.to_string(), 0)];
    let reversed: String = input.chars().rev().collect();
    if seen.insert(reversed.clone()) {
        queue.push((vec!["reverse".to_string()], reversed, 0));
    }

    let mut candidates: Vec<(f64, Vec<String>, String)> = Vec::new();
    let mut idx = 0;
    while idx < queue.len() && queue.len() < MAX_NODES {
        let (path, text, depth) = queue[idx].clone();
        idx += 1;

        if !path.is_empty() {
            if let Some(sc) = score(text.as_bytes()) {
                candidates.push((sc, path.clone(), text.clone()));
            }
        }
        for (name, out) in leaf_steps(&text) {
            if let Some(sc) = score(out.as_bytes()) {
                if sc < LEAF_MIN_SCORE {
                    continue;
                }
                let mut p = path.clone();
                p.push(name);
                candidates.push((sc - LEAF_PENALTY, p, out));
            }
        }

        if depth >= MAX_DEPTH {
            continue;
        }
        for (name, bytes) in decode_steps(&text) {
            if let Some(decoded) = is_printable_text(&bytes) {
                if seen.insert(decoded.clone()) {
                    let mut p = path.clone();
                    p.push(name.to_string());
                    queue.push((p, decoded, depth + 1));
                }
            }
        }
    }

    // keep the best path for each distinct output, only if more readable than the input
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.len().cmp(&b.1.len())));
    let best = candidates.first().map(|c| c.0).unwrap_or(0.0);
    let mut shown: HashSet<String> = HashSet::new();
    let mut lines = Vec::new();
    for (sc, path, text) in candidates {
        if sc <= root_score + 0.5
            || sc < best * 0.6
            || text.trim() == input
            || !shown.insert(text.trim().to_string())
        {
            continue;
        }
        let preview: String = if text.chars().count() > 300 {
            text.chars().take(300).collect::<String>() + "..."
        } else {
            text.clone()
        };
        lines.push(format!(
            "[{:.1}] {}\n{}",
            sc,
            color::cyan(&path.join(" -> ")),
            preview.trim()
        ));
        if lines.len() == TOP_N {
            break;
        }
    }

    if lines.is_empty() {
        Ok("No confident decodings found".to_string())
    } else {
        Ok(lines.join("\n\n"))
    }
}
