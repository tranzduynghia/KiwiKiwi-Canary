//! Text chunker for the independent Canary bot.
#![forbid(unsafe_code)]

#[cfg(feature = "python")]
use pyo3::prelude::*;

#[cfg(feature = "python")]
fn default_limit() -> Py<PyAny> {
    Python::attach(|py| 1900_i32.into_pyobject(py).unwrap().into_any().unbind())
}

#[cfg(feature = "python")]
#[pyfunction(name = "chunk_text", signature = (text, limit=default_limit()))]
fn python_chunk_text(py: Python<'_>, text: &str, limit: Py<PyAny>) -> PyResult<Vec<String>> {
    let builtins = py.import("builtins")?;
    let integer = builtins.getattr("int")?.call1((limit,))?;
    let clamped = builtins
        .getattr("max")?
        .call1((20, builtins.getattr("min")?.call1((integer, 1988))?))?;
    Ok(chunk_text(text, clamped.extract()?))
}

#[cfg(feature = "python")]
#[pymodule]
fn _chunk_text_rust(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(python_chunk_text, module)?)?;
    Ok(())
}

// Python's str.isspace includes the four ASCII information separators,
// which Rust's Unicode White_Space predicate does not include.
fn python_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn nonblank(chars: &[char]) -> bool {
    chars.iter().any(|c| !python_space(*c))
}

fn fences(chars: &[char]) -> usize {
    // Python str.count counts non-overlapping occurrences.
    let mut count = 0;
    let mut i = 0;
    while i + 3 <= chars.len() {
        if chars[i..i + 3] == ['`', '`', '`'] {
            count += 1;
            i += 3;
        } else {
            i += 1;
        }
    }
    count
}

/// Split text with the same code-point boundaries and fence behavior as Python.
///
/// The integer limit is clamped to 20..=1988. Rust strings cannot contain
/// Python's unpaired surrogate code points; those inputs are outside this API.
///
/// ```
/// assert_eq!(kiwikiwi_chunk_text::chunk_text("hello", 1900), vec!["hello"]);
/// ```
pub fn chunk_text(text: &str, limit: i64) -> Vec<String> {
    let safe_limit = limit.clamp(20, 1988) as usize;
    let chars: Vec<char> = text.chars().collect();
    let mut remaining = chars.as_slice();
    let mut chunks = Vec::new();
    let mut reopen = false;
    while remaining.len() > safe_limit {
        let prefix_len = if reopen { 4 } else { 0 };
        let slice_limit = (safe_limit - prefix_len - 4).max(12);
        if prefix_len + remaining.len() <= safe_limit
            && fences(remaining) % 2 == usize::from(reopen)
        {
            break;
        }
        let find = |needle| remaining[..slice_limit].iter().rposition(|c| *c == needle);
        let mut cut = find('\n');
        if cut.is_none_or(|n| n * 2 < slice_limit) {
            cut = find(' ');
        }
        let cut = cut.filter(|n| n * 2 >= slice_limit).unwrap_or(slice_limit);
        let mut piece = Vec::new();
        if reopen {
            piece.extend("```\n".chars());
        }
        piece.extend_from_slice(&remaining[..cut]);
        remaining = &remaining[cut..];
        while remaining.first() == Some(&'\n') {
            remaining = &remaining[1..];
        }
        reopen = fences(&piece) % 2 == 1;
        if reopen {
            piece.extend("\n```".chars());
        }
        chunks.push(piece.iter().take(2000).collect());
    }
    if nonblank(remaining) {
        let mut tail = Vec::new();
        if reopen {
            tail.extend("```\n".chars());
        }
        tail.extend_from_slice(remaining);
        let mut tail = tail.as_slice();
        while tail.len() > 2000 {
            let mut part: String = tail[..1996].iter().collect();
            if fences(&tail[..1996]) % 2 == 1 {
                part.push_str("\n```");
            }
            chunks.push(part);
            tail = &tail[1996..];
        }
        if nonblank(tail) {
            chunks.push(tail.iter().collect());
        }
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::chunk_text;

    #[test]
    fn boundaries_and_whitespace() {
        assert!(chunk_text("\u{1c}\u{2003}\n", 0).is_empty());
        assert_eq!(
            chunk_text(&"😀".repeat(21), 20),
            vec!["😀".repeat(16), "😀".repeat(5)]
        );
        assert_eq!(chunk_text("  x  ", -1), vec!["  x  "]);
    }

    #[test]
    fn fence_is_closed_and_reopened() {
        let chunks = chunk_text(&format!("```\n{}\n```", "x".repeat(40)), 20);
        assert!(chunks.len() > 1);
        assert!(chunks[0].ends_with("\n```"));
        assert!(chunks[1].starts_with("```\n"));
    }
}
