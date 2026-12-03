//! Comment and string stripping plus bracket matching, computed once per source file.

pub(crate) const NONE: usize = usize::MAX;

/// A source file with a comment-free, ASCII-only copy that keeps every offset and line.
pub(crate) struct Source<'a> {
    pub raw: &'a str,
    pub code: String,
    line_starts: Vec<usize>,
    pair: Vec<usize>,
}

fn link(pair: &mut [usize], open: Option<usize>, close: usize) {
    if let Some(open) = open {
        pair[open] = close;
        pair[close] = open;
    }
}

impl<'a> Source<'a> {
    pub(crate) fn new(raw: &'a str) -> Self {
        let code = sanitize(raw);
        let mut line_starts = vec![0];
        let mut pair = vec![NONE; code.len()];
        let mut parens: Vec<usize> = Vec::new();
        let mut braces: Vec<usize> = Vec::new();
        for (i, c) in code.bytes().enumerate() {
            match c {
                b'\n' => line_starts.push(i + 1),
                b'(' => parens.push(i),
                b'{' => braces.push(i),
                b')' => link(&mut pair, parens.pop(), i),
                b'}' => link(&mut pair, braces.pop(), i),
                _ => {}
            }
        }
        Self {
            raw,
            code,
            line_starts,
            pair,
        }
    }

    /// One-based line of a byte offset.
    pub(crate) fn line_of(&self, offset: usize) -> usize {
        self.line_starts.partition_point(|&start| start <= offset)
    }

    /// The matching bracket of the bracket at `index`, in either direction.
    pub(crate) fn partner(&self, index: usize) -> Option<usize> {
        self.pair.get(index).copied().filter(|&p| p != NONE)
    }

    pub(crate) fn slice(&self, from: usize, to: usize) -> &str {
        self.code.get(from..to).unwrap_or("")
    }
}

fn sanitize(raw: &str) -> String {
    let b = raw.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        let next = b.get(i + 1).copied();
        match b[i] {
            b'/' if next == Some(b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    out[i] = b' ';
                    i += 1;
                }
            }
            b'/' if next == Some(b'*') => {
                out[i] = b' ';
                out[i + 1] = b' ';
                i += 2;
                while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                    if b[i] != b'\n' {
                        out[i] = b' ';
                    }
                    i += 1;
                }
                if i < b.len() {
                    out[i] = b' ';
                    out[i + 1] = b' ';
                    i += 2;
                }
            }
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != q && b[i] != b'\n' {
                    if b[i] == b'\\' && i + 1 < b.len() && b[i + 1] != b'\n' {
                        out[i] = b' ';
                        i += 1;
                    }
                    out[i] = b' ';
                    i += 1;
                }
                if i < b.len() && b[i] == q {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    for byte in &mut out {
        if *byte >= 0x80 {
            *byte = b' ';
        }
    }
    String::from_utf8(out).unwrap_or_default()
}
