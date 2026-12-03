//! Tests of the public API and of the `sol-review` binary. Fixtures are inert samples
//! (data only, never executed) kept as `.sol.txt` files and renamed in a temporary directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use proptest::prelude::*;
use solidity_contract_review::Error;
use solidity_contract_review::cli::{parse_args, run};
use solidity_contract_review::report::{Format, render};
use solidity_contract_review::rules::{Finding, Severity, analyze};
use solidity_contract_review::scan::scan_path;

const RULE_FIXTURES: [(&str, &str); 7] = [
    ("SK086-R01", "r01"),
    ("SK086-R02", "r02"),
    ("SK086-R03", "r03"),
    ("SK086-R04", "r04"),
    ("SK086-R05", "r05"),
    ("SK086-R06", "r06"),
    ("SK086-R07", "r07"),
];

struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sk086-{tag}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn put(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn dir(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/{name}.sol.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).unwrap()
}

fn found(name: &str) -> Vec<(&'static str, usize)> {
    analyze(&fixture(name), "x.sol")
        .unwrap()
        .iter()
        .map(|f| (f.rule, f.line))
        .collect()
}

fn sample_dir(tag: &str, name: &str) -> Tmp {
    let tmp = Tmp::new(tag);
    tmp.put(&format!("{name}.sol"), &fixture(name));
    tmp
}

fn cli(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_sol-review"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn args(line: &str) -> Vec<String> {
    line.split(' ').map(String::from).collect()
}

fn rules_in(source: &str) -> Vec<&'static str> {
    analyze(source, "x.sol")
        .unwrap()
        .iter()
        .map(|f| f.rule)
        .collect()
}

#[test]
fn delegatecall_with_options_to_variable_gives_r05() {
    let src = "contract C { function f(address x, bytes memory d) external { x.delegatecall{gas: 1}(d); } }";
    assert!(rules_in(src).contains(&"SK086-R05"));
}

#[test]
fn non_reentrant_function_and_local_writes_do_not_give_r01() {
    let guarded = "contract C { uint a; function f(address x) external nonReentrant { x.call{value: 1}(\"\"); a = 1; } }";
    assert!(!rules_in(guarded).contains(&"SK086-R01"));
    let local = "contract C { function f(address x) external { uint n = 0; (bool ok, ) = x.call{value: 1}(\"\"); require(ok); n = 2; } }";
    assert!(!rules_in(local).contains(&"SK086-R01"));
}

#[test]
fn call_before_balance_update_gives_r01() {
    assert_eq!(found("r01_pos"), vec![("SK086-R01", 10)]);
}

#[test]
fn contract_with_checks_effects_interactions_does_not_give_r01() {
    assert_eq!(found("r01_neg"), vec![]);
}

#[test]
fn set_owner_without_modifier_gives_r02() {
    assert_eq!(found("r02_pos"), vec![("SK086-R02", 8)]);
}

#[test]
fn set_owner_with_modifier_does_not_give_r02() {
    assert_eq!(found("r02_neg"), vec![]);
}

#[test]
fn tx_origin_gives_r03() {
    assert_eq!(found("r03_pos"), vec![("SK086-R02", 8), ("SK086-R03", 9)]);
}

#[test]
fn msg_sender_does_not_give_r03() {
    assert_eq!(found("r03_neg"), vec![]);
}

#[test]
fn unchecked_without_justification_gives_r04() {
    assert_eq!(found("r04_pos"), vec![("SK086-R04", 7)]);
}

#[test]
fn unchecked_with_justification_does_not_give_r04() {
    assert_eq!(found("r04_neg"), vec![]);
}

#[test]
fn delegatecall_to_variable_gives_r05() {
    assert_eq!(found("r05_pos"), vec![("SK086-R05", 7)]);
}

#[test]
fn delegatecall_to_constant_does_not_give_r05() {
    assert_eq!(found("r05_neg"), vec![]);
}

#[test]
fn unchecked_call_result_gives_r06() {
    assert_eq!(found("r06_pos"), vec![("SK086-R06", 10)]);
}

#[test]
fn checked_call_result_does_not_give_r06() {
    assert_eq!(found("r06_neg"), vec![]);
}

#[test]
fn open_selfdestruct_gives_r07() {
    assert_eq!(found("r07_pos"), vec![("SK086-R07", 7)]);
}

#[test]
fn guarded_selfdestruct_does_not_give_r07() {
    assert_eq!(found("r07_neg"), vec![]);
}

#[test]
fn every_rule_has_a_positive_and_a_negative_end_to_end_case() {
    for (rule, stem) in RULE_FIXTURES {
        let pos = sample_dir(&format!("e2e-{stem}-pos"), &format!("{stem}_pos"));
        let (code, out, _) = cli(&["scan", pos.dir(), "--format", "json"]);
        assert_eq!(code, 1, "{rule}");
        assert!(
            out.contains(&format!("\"rule\":\"{rule}\"")),
            "{rule}: {out}"
        );
        let neg = sample_dir(&format!("e2e-{stem}-neg"), &format!("{stem}_neg"));
        let (code, out, _) = cli(&["scan", neg.dir(), "--format", "json"]);
        assert_eq!(code, 0, "{rule}");
        assert!(out.contains("\"count\":0"), "{rule}: {out}");
    }
}

#[test]
fn directory_without_sol_files_exits_0() {
    let tmp = Tmp::new("no-sol");
    tmp.put("notes.txt", &fixture("r01_pos"));
    let (code, out, _) = cli(&["scan", tmp.dir()]);
    assert_eq!(code, 0);
    assert!(out.contains("No findings."));
}

#[test]
fn output_is_byte_identical_across_2_runs() {
    let tmp = Tmp::new("determinism");
    for name in ["r01_pos", "r03_pos", "r06_pos", "r02_neg"] {
        tmp.put(&format!("{name}.sol"), &fixture(name));
    }
    for format in ["json", "md"] {
        let first = cli(&["scan", tmp.dir(), "--format", format]);
        let second = cli(&["scan", tmp.dir(), "--format", format]);
        assert_eq!(first, second);
        assert_eq!(first.0, 1);
    }
}

#[test]
fn run_supports_format_json_and_format_md() {
    let tmp = sample_dir("run-formats", "r01_pos");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let line = format!("scan {} --format json", tmp.dir());
    assert_eq!(run(&args(&line), &mut out, &mut err), 1);
    let json = String::from_utf8(out).unwrap();
    assert!(json.starts_with("{\"count\":1,\"findings\":[{\"file\":\""));
    assert!(json.contains("\"line\":10,\"rule\":\"SK086-R01\",\"severity\":\"error\""));
    let mut out = Vec::new();
    let line = format!("scan {} --format md", tmp.dir());
    assert_eq!(run(&args(&line), &mut out, &mut err), 1);
    let md = String::from_utf8(out).unwrap();
    assert!(md.starts_with("# Solidity contract review\n\nFindings: 1\n"));
    assert!(md.contains("r01_pos.sol:10` **SK086-R01** (error):"));
    assert_eq!(err.len(), 0);
}

#[test]
fn usage_errors_exit_2() {
    let tmp = sample_dir("usage", "r01_neg");
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["scan"],
        vec!["scan", tmp.dir(), "--format", "xml"],
        vec!["scan", tmp.dir(), "--format"],
        vec!["scan", tmp.dir(), tmp.dir()],
        vec!["scan", tmp.dir(), "--bogus"],
        vec!["review", tmp.dir()],
        vec!["scan", "/definitely/not/here"],
    ];
    for case in cases {
        let (code, out, err) = cli(&case);
        assert_eq!(code, 2, "{case:?}");
        assert_eq!(out.len(), 0);
        assert!(err.starts_with("error ["), "{err}");
    }
}

#[test]
fn parse_args_variants() {
    let ok = parse_args(&args("scan contracts --format=json")).unwrap();
    assert_eq!(ok.path, "contracts");
    assert_eq!(ok.format, Format::Json);
    assert_eq!(parse_args(&args("scan a")).unwrap().format, Format::Md);
    assert!(matches!(parse_args(&args("scan")), Err(Error::Usage(_))));
    assert!(parse_args(&args("scan a --format=yaml")).is_err());
}

#[test]
fn long_option_names_are_truncated_in_errors() {
    let long = format!("scan --{}", "x".repeat(500));
    let err = parse_args(&args(&long)).unwrap_err();
    assert!(err.to_string().chars().count() <= 120);
}

#[test]
fn error_codes_are_stable() {
    let codes = [
        (Error::Usage(String::new()), "usage"),
        (Error::NotFound, "not_found"),
        (Error::Io, "io"),
        (Error::TooLarge, "file_too_large"),
        (Error::TooManyFiles, "too_many_files"),
        (Error::TooDeep, "too_deep"),
    ];
    for (error, code) in codes {
        assert_eq!(error.code(), code);
        assert!(error.to_string().chars().count() < 200);
    }
}

#[test]
fn oversized_source_is_rejected() {
    let big = "a".repeat(solidity_contract_review::rules::MAX_SOURCE_BYTES + 1);
    assert_eq!(analyze(&big, "x.sol"), Err(Error::TooLarge));
    let tmp = Tmp::new("big");
    tmp.put("big.sol", &big);
    assert_eq!(scan_path(&tmp.0), Err(Error::TooLarge));
}

#[test]
fn deep_directory_trees_are_rejected() {
    let tmp = Tmp::new("deep");
    let mut deep = tmp.0.clone();
    for _ in 0..34 {
        deep.push("d");
    }
    fs::create_dir_all(&deep).unwrap();
    assert_eq!(scan_path(&tmp.0), Err(Error::TooDeep));
}

#[test]
fn hidden_directories_and_other_extensions_are_skipped() {
    let tmp = Tmp::new("hidden");
    fs::create_dir_all(tmp.0.join(".hidden")).unwrap();
    tmp.put(".hidden/a.sol", &fixture("r01_pos"));
    tmp.put("b.txt", &fixture("r01_pos"));
    assert_eq!(scan_path(&tmp.0), Ok(vec![]));
    assert_eq!(scan_path(&tmp.0.join("b.txt")), Ok(vec![]));
}

#[test]
fn nested_files_are_reported_in_sorted_order() {
    let tmp = Tmp::new("nested");
    fs::create_dir_all(tmp.0.join("sub")).unwrap();
    tmp.put("sub/z.sol", &fixture("r07_pos"));
    tmp.put("a.sol", &fixture("r01_pos"));
    let findings = scan_path(&tmp.0).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(findings[0].file.ends_with("/a.sol"));
    assert!(findings[1].file.ends_with("/sub/z.sol"));
}

#[test]
fn json_output_escapes_special_characters() {
    let finding = Finding {
        file: "a\"b\ny\u{1}\\".to_string(),
        line: 3,
        rule: "SK086-R03",
        severity: Severity::Warning,
        message: "tab\there\r".to_string(),
    };
    let json = render(&[finding], Format::Json);
    assert!(json.contains(r#""file":"a\"b\ny\u0001\\""#), "{json}");
    assert!(json.contains(r#""message":"tab\there\r""#), "{json}");
    assert!(json.contains("\"severity\":\"warning\""));
}

#[test]
fn comments_and_strings_never_trigger_rules() {
    let source = "contract A {\n    // require(tx.origin == a);\n    /* x.delegatecall(data) */\n    string s = \"require(tx.origin == a)\";\n}\n";
    assert_eq!(rules_in(source), Vec::<&str>::new());
}

#[test]
fn neighbouring_tokens_do_not_confuse_the_rules() {
    let source = "contract A {\n    function f(address t, bytes calldata d) external view {\n        t.delegatecallX(d);\n        uncheckedFoo { 1 + 2 }\n    }\n}\n";
    assert_eq!(rules_in(source), Vec::<&str>::new());
    let nested = "contract A { function f(address t) external { (bool ok, ) = address(t).delegatecall(\"\"); require(ok); } }";
    assert_eq!(rules_in(nested), vec!["SK086-R05"]);
}

#[test]
fn deposits_keyed_by_msg_sender_are_not_privileged_writes() {
    let source = "contract A { mapping(address => uint) b; function deposit() external payable { b[msg.sender] += msg.value; } }";
    assert_eq!(rules_in(source), Vec::<&str>::new());
}

#[test]
fn comparisons_are_not_assignments() {
    let source = "contract A { uint x; function f(uint a) external { if (a == 1 || a >= 2 || a <= 3 || a != 4) { return; } } }";
    assert_eq!(rules_in(source), Vec::<&str>::new());
}

#[test]
fn compound_and_collection_writes_are_state_writes() {
    for body in [
        "n++;",
        "delete m[1];",
        "arr.push(1);",
        "x >>= 1;",
        "x <<= 1;",
    ] {
        let source = format!("contract A {{ function f() external {{ {body} }} }}");
        assert_eq!(rules_in(&source), vec!["SK086-R02"], "{body}");
    }
}

#[test]
fn unbalanced_and_truncated_sources_do_not_panic() {
    for source in [
        "function f() external {",
        "function",
        "function f(",
        "function f() external",
        "function () external x; unchecked {",
        "unchecked { a + b",
        "x.delegatecall(",
        "selfdestruct(",
        "function f() public { selfdestruct(msg.sender)",
    ] {
        assert!(analyze(source, "x.sol").is_ok(), "{source}");
    }
}

#[test]
fn unchecked_comment_on_the_same_or_next_line_counts() {
    let same = "contract A { function f(uint a) external pure returns (uint) {\n unchecked { return a + 1; } // safe: bounded\n } }";
    assert_eq!(rules_in(same), Vec::<&str>::new());
    let next = "contract A { function f(uint a) external pure returns (uint) {\n unchecked {\n // safe: bounded\n return a + 1; } } }";
    assert_eq!(rules_in(next), Vec::<&str>::new());
    let none = "contract A { function f(uint a) external pure returns (uint) {\n unchecked { return a; } } }";
    assert_eq!(rules_in(none), Vec::<&str>::new());
}

fn token() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("function f() public {"),
        Just("function g(address a) external onlyOwner {"),
        Just("}"),
        Just("x = 1;"),
        Just("unchecked {"),
        Just("a + b;"),
        Just("(bool ok, ) = a.call{value: 1}(\"\");"),
        Just("require(ok);"),
        Just("a.delegatecall(d);"),
        Just("selfdestruct(a);"),
        Just("tx.origin == o"),
        Just("// note\n"),
    ]
}

proptest! {
    #[test]
    fn analysis_is_total_and_deterministic(input in "\\PC*") {
        let first = analyze(&input, "x.sol");
        prop_assert_eq!(&first, &analyze(&input, "x.sol"));
        prop_assert!(first.is_ok());
    }

    #[test]
    fn findings_are_sorted_with_valid_lines(parts in proptest::collection::vec(token(), 0..40)) {
        let source = parts.join("\n");
        let findings = analyze(&source, "x.sol").unwrap();
        let lines = source.lines().count() + 1;
        for pair in findings.windows(2) {
            prop_assert!(pair[0] <= pair[1]);
        }
        for f in &findings {
            prop_assert!(f.line >= 1 && f.line <= lines);
        }
        prop_assert_eq!(render(&findings, Format::Json), render(&findings, Format::Json));
    }
}
