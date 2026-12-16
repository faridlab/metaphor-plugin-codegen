//! Blanking Rust comments and literals before matching, so prose and strings never count.
//!
//! Every byte of a comment, string or char literal becomes a space (newlines are kept), so the
//! blanked text has the same byte offsets and line numbers as the source: a match found in the
//! blanked text points at the same place in the source.

/// The source with every comment, string and char literal blanked.
#[must_use]
pub fn blank_literals(src: &str) -> String {
    blank(src, false)
}

/// The source with every comment blanked; strings and char literals kept.
#[must_use]
pub fn blank_comments(src: &str) -> String {
    blank(src, true)
}

fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// A string literal opening at `at` (`"`, `b"`, `c"`, `r#"`, `br"`, ...): where its body starts
/// and, for a raw string, how many `#` close it. A raw opening is preferred, as `r#*"` is tried
/// before a plain quote.
fn string_open(src: &[u8], at: usize) -> Option<(usize, Option<usize>)> {
    let prefixed = matches!(src.get(at), Some(b'b' | b'c'));
    let starts: &[usize] = if prefixed { &[at + 1, at] } else { &[at] };
    for &start in starts {
        if src.get(start) == Some(&b'r') {
            let mut i = start + 1;
            while src.get(i) == Some(&b'#') {
                i += 1;
            }
            if src.get(i) == Some(&b'"') {
                return Some((i + 1, Some(i - start - 1)));
            }
        }
    }
    starts
        .iter()
        .find(|&&start| src.get(start) == Some(&b'"'))
        .map(|&start| (start + 1, None))
}

/// The byte length of the UTF-8 character that starts with `lead`.
fn char_len(lead: u8) -> usize {
    match lead {
        0xF0..=0xFF => 4,
        0xE0..=0xEF => 3,
        0xC0..=0xDF => 2,
        _ => 1,
    }
}

/// A char literal at `at` (`'x'`, `'\n'`, `'\u{..}'`, `'\x41'`, `b'x'`): where it ends. A
/// lifetime (`'a`) is no literal.
fn char_literal(src: &[u8], at: usize) -> Option<usize> {
    let quote = match (src.get(at), src.get(at + 1)) {
        (Some(b'b'), Some(b'\'')) => at + 1,
        (Some(b'\''), _) => at,
        _ => return None,
    };
    let body = quote + 1;
    let closed = |end: usize| (src.get(end) == Some(&b'\'')).then_some(end + 1);
    match src.get(body) {
        Some(b'\\') => {
            let esc = body + 1;
            if src.get(esc) == Some(&b'u') && src.get(esc + 1) == Some(&b'{') {
                let mut i = esc + 2;
                while src
                    .get(i)
                    .is_some_and(|c| c.is_ascii_hexdigit() || *c == b'_')
                {
                    i += 1;
                }
                if src.get(i) == Some(&b'}') {
                    if let Some(end) = closed(i + 1) {
                        return Some(end);
                    }
                }
            }
            if src.get(esc) == Some(&b'x')
                && src.get(esc + 1).is_some_and(u8::is_ascii_hexdigit)
                && src.get(esc + 2).is_some_and(u8::is_ascii_hexdigit)
            {
                if let Some(end) = closed(esc + 3) {
                    return Some(end);
                }
            }
            match src.get(esc) {
                Some(b'\n') | None => None,
                Some(&c) => closed(esc + char_len(c)),
            }
        }
        Some(b'\'' | b'\n') | None => None,
        Some(&c) => closed(body + char_len(c)),
    }
}

fn blank(text: &str, keep_strings: bool) -> String {
    let src = text.as_bytes();
    let n = src.len();
    let mut out = src.to_vec();
    let mut blank_range = |from: usize, to: usize| {
        for byte in out.iter_mut().take(to.min(n)).skip(from) {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    };
    let mut i = 0;
    while i < n {
        let after_ident = i > 0 && src.get(i - 1).is_some_and(|b| is_ident(*b));
        let rest = src.get(i..).unwrap_or_default();
        if rest.starts_with(b"//") {
            let end = (i..n).find(|&j| src.get(j) == Some(&b'\n')).unwrap_or(n);
            blank_range(i, end);
            i = end;
        } else if rest.starts_with(b"/*") {
            let (mut depth, mut j) = (1, i + 2);
            while j < n && depth > 0 {
                let at = src.get(j..).unwrap_or_default();
                if at.starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if at.starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank_range(i, j);
            i = j;
        } else if let Some((open, hashes)) = string_open(src, i).filter(|_| !after_ident) {
            let end = if let Some(hashes) = hashes {
                let close = format!("\"{}", "#".repeat(hashes)).into_bytes();
                (open..n)
                    .find(|&j| src.get(j..).is_some_and(|s| s.starts_with(&close)))
                    .map_or(n, |j| j + close.len())
            } else {
                let mut end = open;
                while end < n && src.get(end) != Some(&b'"') {
                    end += if src.get(end) == Some(&b'\\') { 2 } else { 1 };
                }
                end + 1
            };
            if !keep_strings {
                blank_range(i, end);
            }
            i = end;
        } else if let Some(end) = char_literal(src, i).filter(|_| !after_ident) {
            if !keep_strings {
                blank_range(i, end);
            }
            i = end;
        } else {
            i += src.get(i).map_or(1, |b| char_len(*b));
        }
    }
    // Only whole characters inside literals were replaced, byte by byte, with ASCII spaces, so
    // the result is still UTF-8; a lossy read keeps this panic-free all the same.
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// The offset where the statement holding `pos` starts: after the previous `;`, `{` or `}`, with
/// leading whitespace skipped. `code` is blanked text.
#[must_use]
pub fn statement_start(code: &str, pos: usize) -> usize {
    let head = code.get(..pos).unwrap_or(code);
    let mut k = head.rfind([';', '{', '}']).map_or(0, |p| p + 1);
    for c in code.get(k..pos).unwrap_or_default().chars() {
        if !c.is_whitespace() {
            break;
        }
        k += c.len_utf8();
    }
    k
}

#[cfg(test)]
#[path = "blank_tests.rs"]
mod tests;
