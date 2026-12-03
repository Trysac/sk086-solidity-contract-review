//! Json and Markdown rendering of findings.

use std::fmt::Write as _;

use crate::rules::Finding;

/// Output format of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// One json object.
    Json,
    /// A Markdown list.
    Md,
}

/// Renders findings in the requested format; the output depends only on the input.
#[must_use]
pub fn render(findings: &[Finding], format: Format) -> String {
    match format {
        Format::Json => render_json(findings),
        Format::Md => render_md(findings),
    }
}

fn json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            _ => out.push(c),
        }
    }
    out.push('"');
}

fn render_json(findings: &[Finding]) -> String {
    let mut out = format!("{{\"count\":{},\"findings\":[", findings.len());
    for (i, f) in findings.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"file\":");
        json_str(&mut out, &f.file);
        let _ = write!(
            out,
            ",\"line\":{},\"rule\":\"{}\",\"severity\":\"{}\",\"message\":",
            f.line,
            f.rule,
            f.severity.as_str()
        );
        json_str(&mut out, &f.message);
        out.push('}');
    }
    out.push_str("]}\n");
    out
}

fn render_md(findings: &[Finding]) -> String {
    let mut out = String::from("# Solidity contract review\n\n");
    if findings.is_empty() {
        out.push_str("No findings.\n");
        return out;
    }
    let _ = writeln!(out, "Findings: {}\n", findings.len());
    for f in findings {
        let _ = writeln!(
            out,
            "- `{}:{}` **{}** ({}): {}",
            f.file,
            f.line,
            f.rule,
            f.severity.as_str(),
            f.message
        );
    }
    out
}
