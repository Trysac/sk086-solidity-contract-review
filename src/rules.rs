//! The seven SK086 rules: line and token heuristics over comment-free source text.

use std::collections::HashSet;

use crate::error::Error;
use crate::lexer::Source;

/// Largest source text accepted by [`analyze`], in bytes.
pub const MAX_SOURCE_BYTES: usize = 1_048_576;
const MAX_FRAGMENTS: usize = 5_000;
const R01: usize = 0;
const R02: usize = 1;
const R03: usize = 2;
const R04: usize = 3;
const R05: usize = 4;
const R06: usize = 5;
const R07: usize = 6;
const NOT_STATEMENTS: [&str; 12] = [
    "for",
    "if",
    "while",
    "require",
    "assert",
    "return",
    "emit",
    "revert",
    "else",
    "do",
    "unchecked",
    "try",
];

type Frag<'a> = (usize, &'a str);

/// How serious a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Likely exploitable pattern.
    Error,
    /// Pattern that needs a justification.
    Warning,
}

impl Severity {
    /// Lower-case name used in the reports.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// Static description of a rule.
#[derive(Debug, Clone, Copy)]
pub struct RuleInfo {
    /// Rule identifier such as `SK086-R01`.
    pub id: &'static str,
    /// Severity of its findings.
    pub severity: Severity,
    /// One-line description used as the finding message.
    pub summary: &'static str,
}

/// Every rule, in identifier order.
pub const RULES: [RuleInfo; 7] = [
    RuleInfo {
        id: "SK086-R01",
        severity: Severity::Error,
        summary: "external call happens before a state update (reentrancy risk)",
    },
    RuleInfo {
        id: "SK086-R02",
        severity: Severity::Error,
        summary: "external function changes state without access control",
    },
    RuleInfo {
        id: "SK086-R03",
        severity: Severity::Error,
        summary: "tx.origin used to authorize",
    },
    RuleInfo {
        id: "SK086-R04",
        severity: Severity::Warning,
        summary: "arithmetic in an unchecked block without a justification comment",
    },
    RuleInfo {
        id: "SK086-R05",
        severity: Severity::Error,
        summary: "delegatecall to a variable address",
    },
    RuleInfo {
        id: "SK086-R06",
        severity: Severity::Error,
        summary: "return value of a low-level call is not checked",
    },
    RuleInfo {
        id: "SK086-R07",
        severity: Severity::Error,
        summary: "selfdestruct reachable without access control",
    },
];

/// One reported problem. Findings sort by file, line and rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Path of the file as given to the scanner.
    pub file: String,
    /// One-based line.
    pub line: usize,
    /// Rule identifier.
    pub rule: &'static str,
    /// Severity of the rule.
    pub severity: Severity,
    /// Human-readable message.
    pub message: String,
}

fn make(file: &str, line: usize, rule: usize, func: Option<&str>) -> Finding {
    let info = &RULES[rule];
    let message = match func {
        Some(name) => format!("{} (function {name})", info.summary),
        None => info.summary.to_string(),
    };
    Finding {
        file: file.to_string(),
        line,
        rule: info.id,
        severity: info.severity,
        message,
    }
}

/// Reviews one Solidity source text and returns its findings, sorted and without duplicates.
///
/// # Errors
///
/// Returns [`Error::TooLarge`] when the text is longer than [`MAX_SOURCE_BYTES`].
pub fn analyze(source: &str, file: &str) -> Result<Vec<Finding>, Error> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(Error::TooLarge);
    }
    let src = Source::new(source);
    let mut out = Vec::new();
    check_tx_origin(&src, file, &mut out);
    check_unchecked(&src, file, &mut out);
    check_delegatecall(&src, file, &mut out);
    for func in find_functions(&src) {
        check_function(&src, &func, file, &mut out);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

fn find_word(code: &str, word: &str, from: usize) -> Option<usize> {
    let b = code.as_bytes();
    let mut at = from;
    while let Some(rel) = code.get(at..)?.find(word) {
        let start = at + rel;
        let end = start + word.len();
        let before = start == 0 || !is_ident(b[start - 1]);
        let after = end >= b.len() || !is_ident(b[end]);
        if before && after {
            return Some(start);
        }
        at = start + 1;
    }
    None
}

fn first_word(s: &str) -> &str {
    let end = s.bytes().position(|c| !is_ident(c)).unwrap_or(s.len());
    s.get(..end).unwrap_or("")
}

struct Func {
    name: String,
    start: usize,
    open: usize,
    close: usize,
    public: bool,
    view: bool,
    modifier: Mods,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mods {
    None,
    Some,
    Reentrancy,
}

struct Tail {
    hidden: bool,
    view: bool,
    modifier: Mods,
}

fn find_functions(src: &Source<'_>) -> Vec<Func> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(p) = find_word(&src.code, "function", cursor) {
        cursor = p + "function".len();
        if let Some((func, next)) = parse_function(src, p) {
            cursor = next.max(cursor);
            out.push(func);
        }
    }
    out
}

fn parse_function(src: &Source<'_>, p: usize) -> Option<(Func, usize)> {
    let code = src.code.as_str();
    let after = p + "function".len();
    let window = code.get(after..(after + 256).min(code.len()))?;
    let open = after + window.find('(')?;
    let name = code.get(after..open)?.trim();
    if name.is_empty() || !name.bytes().all(is_ident) {
        return None;
    }
    let close = src.partner(open)?;
    let limit = (close + 1 + 2048).min(code.len());
    let brace = close + 1 + code.get(close + 1..limit)?.find([';', '{'])?;
    if code.as_bytes()[brace] == b';' {
        return None;
    }
    let tail = analyze_tail(src, close + 1, brace);
    let end = src.partner(brace).unwrap_or(code.len());
    let func = Func {
        name: name.chars().take(64).collect(),
        start: p,
        open: brace,
        close: end,
        public: !tail.hidden,
        view: tail.view,
        modifier: tail.modifier,
    };
    Some((func, end))
}

fn analyze_tail(src: &Source<'_>, from: usize, to: usize) -> Tail {
    let code = src.code.as_str();
    let b = code.as_bytes();
    let mut tail = Tail {
        hidden: false,
        view: false,
        modifier: Mods::None,
    };
    let mut i = from;
    while i < to {
        if !(b[i].is_ascii_alphabetic() || b[i] == b'_') {
            i += 1;
            continue;
        }
        let start = i;
        while i < to && is_ident(b[i]) {
            i += 1;
        }
        match &code[start..i] {
            "internal" | "private" => tail.hidden = true,
            "view" | "pure" => tail.view = true,
            "external" | "public" | "payable" | "virtual" | "override" | "returns"
            | "nonpayable" | "constant" => {}
            other => {
                let lower = other.to_ascii_lowercase();
                if lower.contains("nonreentrant") || lower.contains("lock") {
                    tail.modifier = Mods::Reentrancy;
                } else if tail.modifier == Mods::None {
                    tail.modifier = Mods::Some;
                }
            }
        }
        let mut k = i;
        while k < to && b[k].is_ascii_whitespace() {
            k += 1;
        }
        if k < to && b[k] == b'(' {
            i = src.partner(k).map_or(to, |c| c + 1);
        }
    }
    tail
}

fn push_frag<'a>(out: &mut Vec<Frag<'a>>, from: usize, text: &'a str) {
    let trimmed_start = text.trim_start();
    let trimmed = trimmed_start.trim_end();
    if !trimmed.is_empty() {
        out.push((from + (text.len() - trimmed_start.len()), trimmed));
    }
}

/// Splits a body into statement fragments at `;`, `{` and `}` outside parentheses.
/// Call options such as `call{value: x}` stay inside their statement.
fn fragments<'a>(src: &'a Source<'_>, start: usize, end: usize) -> Vec<Frag<'a>> {
    let code = src.code.as_str();
    let b = code.as_bytes();
    let end = end.min(b.len());
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut from = start;
    let mut i = start;
    while i < end && out.len() < MAX_FRAGMENTS {
        match b[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b';' | b'{' | b'}' if depth == 0 => {
                let text = code.get(from..i).unwrap_or("");
                if b[i] == b'{' && text.trim_end().ends_with("call") {
                    if let Some(close) = src.partner(i) {
                        i = close;
                    }
                } else {
                    push_frag(&mut out, from, text);
                    from = i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    if out.len() < MAX_FRAGMENTS {
        push_frag(&mut out, from, code.get(from..end).unwrap_or(""));
    }
    out
}

fn assignment_pos(t: &str) -> Option<usize> {
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'=' {
            let next = b.get(i + 1).copied();
            if next == Some(b'=') || next == Some(b'>') {
                i += 2;
                continue;
            }
            let prev = if i > 0 { b[i - 1] } else { 0 };
            let prev2 = if i > 1 { b[i - 2] } else { 0 };
            let comparison = prev == b'!' || ((prev == b'<' || prev == b'>') && prev2 != prev);
            if !comparison {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn strip_brackets(s: &str) -> String {
    let mut depth = 0usize;
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

fn is_state_write(frag: &str) -> bool {
    let t = frag.trim();
    let first = first_word(t);
    if NOT_STATEMENTS.contains(&first) || t.starts_with('(') {
        return false;
    }
    if first == "delete" || t.contains(".push(") || t.contains(".pop(") {
        return true;
    }
    let Some(eq) = assignment_pos(t) else {
        return t.contains("++") || t.contains("--");
    };
    let lhs = t
        .get(..eq)
        .unwrap_or("")
        .trim_end_matches(|c: char| "+-*/%|&^<>".contains(c));
    strip_brackets(lhs).split_whitespace().count() == 1
}

fn writes_unprivileged(t: &str) -> bool {
    if !is_state_write(t) {
        return false;
    }
    let head = assignment_pos(t).and_then(|p| t.get(..p)).unwrap_or(t);
    !head.contains("msg.sender")
}

fn has_member_call(frag: &str, names: &[&str]) -> bool {
    names.iter().any(|name| {
        let pat = format!(".{name}");
        frag.match_indices(pat.as_str()).any(|(i, _)| {
            let rest = frag.get(i + pat.len()..).unwrap_or("");
            let open = rest.trim_start();
            rest.bytes().next().is_none_or(|c| !is_ident(c))
                && (open.starts_with('{') || open.starts_with('('))
        })
    })
}

fn has_guard(frags: &[Frag<'_>], body: &str) -> bool {
    frags.iter().any(|&(_, t)| {
        matches!(first_word(t), "require" | "assert" | "if")
            && (t.contains("msg.sender") || t.contains("_msgSender"))
    }) || ["_check", "_only", "_auth", "_require"]
        .iter()
        .any(|k| body.contains(k))
}

/// Name of a local variable declared by a statement such as `uint256 x = 1`.
fn declared_local(t: &str) -> Option<&str> {
    let decl = t.split('=').next().unwrap_or("");
    let words: Vec<&str> = decl.split_whitespace().collect();
    let first = *words.first()?;
    let typed = ["uint", "int", "bool", "address", "bytes", "string"]
        .iter()
        .any(|p| first.starts_with(p));
    (words.len() >= 2 && typed).then(|| words[words.len() - 1])
}

fn bound_name(t: &str, eq: usize) -> Option<&str> {
    let lhs = t
        .get(..eq)?
        .trim_end_matches(|c: char| "+-*/%|&^<>".contains(c))
        .trim();
    let inner = match lhs.strip_prefix('(') {
        Some(rest) => rest.split([',', ')']).next().unwrap_or(""),
        None => lhs,
    };
    let name = inner.split_whitespace().last()?;
    (name != "_").then_some(name)
}

fn check_function(src: &Source<'_>, f: &Func, file: &str, out: &mut Vec<Finding>) {
    let frags = fragments(src, f.open + 1, f.close);
    let body = src.slice(f.open + 1, f.close);
    let guarded = f.modifier != Mods::None || has_guard(&frags, body);
    let name = Some(f.name.as_str());
    if f.public && !f.view && !guarded && frags.iter().any(|&(_, t)| writes_unprivileged(t)) {
        out.push(make(file, src.line_of(f.start), R02, name));
    }
    let reentrancy_guard = f.modifier == Mods::Reentrancy;
    let locals: HashSet<&str> = frags
        .iter()
        .filter_map(|&(_, t)| declared_local(t))
        .collect();
    if let Some(k) = frags
        .iter()
        .position(|&(_, t)| has_member_call(t, &["call"]))
        && !reentrancy_guard
        && frags[k + 1..]
            .iter()
            .any(|&(_, t)| is_state_write(t) && !locals.contains(first_word(t.trim())))
    {
        out.push(make(file, src.line_of(frags[k].0), R01, name));
    }
    for (k, &(offset, t)) in frags.iter().enumerate() {
        let names = ["call", "send", "delegatecall", "staticcall"];
        if !has_member_call(t, &names) || is_checking_statement(t) {
            continue;
        }
        let checked = assignment_pos(t)
            .and_then(|eq| bound_name(t, eq))
            .is_some_and(|var| {
                frags[k + 1..]
                    .iter()
                    .any(|&(_, u)| is_checking_statement(u) && find_word(u, var, 0).is_some())
            });
        if !checked {
            out.push(make(file, src.line_of(offset), R06, name));
        }
    }
    if f.public && !guarded {
        let mut from = f.open + 1;
        while let Some(p) = find_word(&src.code, "selfdestruct", from) {
            if p >= f.close {
                break;
            }
            from = p + 1;
            let rest = src.code.get(p + "selfdestruct".len()..).unwrap_or("");
            if rest.trim_start().starts_with('(') {
                out.push(make(file, src.line_of(p), R07, name));
            }
        }
    }
}

fn is_checking_statement(t: &str) -> bool {
    matches!(first_word(t), "require" | "assert" | "if" | "return")
}

fn check_tx_origin(src: &Source<'_>, file: &str, out: &mut Vec<Finding>) {
    for (i, line) in src.code.lines().enumerate() {
        if !line.contains("tx.origin") {
            continue;
        }
        let compared = line.contains("==") || line.contains("!=");
        let guarded = ["require", "if", "assert"]
            .iter()
            .any(|k| find_word(line, k, 0).is_some());
        if compared || guarded {
            out.push(make(file, i + 1, R03, None));
        }
    }
}

fn justified(lines: &[&str], idx: usize) -> bool {
    let current = lines.get(idx).copied().unwrap_or("");
    if current.contains("//") || current.contains("/*") {
        return true;
    }
    let prev = idx
        .checked_sub(1)
        .and_then(|i| lines.get(i))
        .copied()
        .unwrap_or("")
        .trim();
    let next = lines.get(idx + 1).copied().unwrap_or("").trim();
    prev.starts_with("//")
        || prev.starts_with("/*")
        || prev.starts_with('*')
        || prev.ends_with("*/")
        || next.starts_with("//")
        || next.starts_with("/*")
}

fn check_unchecked(src: &Source<'_>, file: &str, out: &mut Vec<Finding>) {
    let lines: Vec<&str> = src.raw.lines().collect();
    let code = src.code.as_str();
    let mut cursor = 0;
    while let Some(p) = find_word(code, "unchecked", cursor) {
        cursor = p + "unchecked".len();
        let rest = &code[cursor..];
        let trimmed = rest.trim_start();
        if !trimmed.starts_with('{') {
            continue;
        }
        let open = cursor + (rest.len() - trimmed.len());
        let Some(close) = src.partner(open) else {
            continue;
        };
        let arithmetic = src
            .slice(open + 1, close)
            .bytes()
            .take(4096)
            .any(|c| b"+-*/%".contains(&c));
        let line = src.line_of(p);
        if arithmetic && !justified(&lines, line - 1) {
            out.push(make(file, line, R04, None));
        }
    }
}

fn constant_names(code: &str) -> HashSet<&str> {
    let mut names = HashSet::new();
    for segment in code.split(';') {
        if find_word(segment, "constant", 0).is_some()
            || find_word(segment, "immutable", 0).is_some()
        {
            let decl = segment.split('=').next().unwrap_or("");
            if let Some(name) = decl.split_whitespace().last() {
                names.insert(name);
            }
        }
    }
    names
}

fn target_before(src: &Source<'_>, end: usize) -> String {
    let b = src.code.as_bytes();
    let mut start = end;
    let mut steps = 0;
    while start > 0 && steps < 512 {
        steps += 1;
        let c = b[start - 1];
        if c == b')' || c == b']' {
            match src.partner(start - 1) {
                Some(open) => start = open,
                None => break,
            }
        } else if is_ident(c) || c == b'.' {
            start -= 1;
        } else {
            break;
        }
    }
    src.slice(start, end)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

fn check_delegatecall(src: &Source<'_>, file: &str, out: &mut Vec<Finding>) {
    let constants = constant_names(&src.code);
    for (i, _) in src.code.match_indices(".delegatecall") {
        let rest = src.code.get(i + ".delegatecall".len()..).unwrap_or("");
        let mut open = rest.trim_start();
        if open.starts_with('{') {
            let at = i + ".delegatecall".len() + (rest.len() - open.len());
            let Some(close) = src.partner(at) else {
                continue;
            };
            open = src.code.get(close + 1..).unwrap_or("").trim_start();
        }
        if !open.starts_with('(') {
            continue;
        }
        let target = target_before(src, i);
        let fixed = target.contains("address(this)")
            || target.contains("0x")
            || target
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
                .any(|word| constants.contains(word));
        if !fixed {
            out.push(make(file, src.line_of(i), R05, None));
        }
    }
}
