//! Documentation acceptance checks. Only public files are read; the private
//! pack is never opened here, its names are only checked as absent from the lite skill.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

#[test]
fn skill_md_frontmatter_has_use_when_clause() {
    let text = read("skill/solidity-contract-review/SKILL.md");
    assert!(text.starts_with("---\n"));
    assert!(text.contains("name: solidity-contract-review"));
    assert!(text.contains("Use when"));
    let expected = "description: \"Defensive static review of your own Solidity contracts: reentrancy, access control, unchecked arithmetic and unsafe calls. Reads .sol files only; never deploys or touches a chain. Use when reviewing your own Solidity contracts before a deployment or audit.\"";
    assert!(text.lines().any(|l| l == expected));
}

fn lite_scan(fixtures: &[(&str, &str)], tag: &str) -> (i32, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("sk086-lite-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (fixture, name) in fixtures {
        let text = read(&format!("tests/fixtures/{fixture}.sol.txt"));
        fs::write(dir.join(name), text).unwrap();
    }
    let script = root.join("skill/solidity-contract-review/scripts/scan.sh");
    let out = std::process::Command::new("sh")
        .arg(script)
        .arg(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn lite_scripts_report_r01_r03_r06_and_exit_codes() {
    for (rule, fixture) in [("R01", "r01"), ("R03", "r03"), ("R06", "r06")] {
        let (code, out) = lite_scan(&[(&format!("{fixture}_pos"), "a.sol")], rule);
        assert_eq!(code, 1, "{rule} positive: {out}");
        assert!(out.contains("a.sol:") && out.contains(&format!("SK086-{rule}")));
        let (code, out) = lite_scan(&[(&format!("{fixture}_neg"), "a.sol")], rule);
        assert_eq!(code, 0, "{rule} negative: {out}");
    }
    let (code, out) = lite_scan(&[], "empty");
    assert_eq!((code, out.as_str()), (0, ""));
}

#[test]
fn lite_script_usage_error_exits_2() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skill/solidity-contract-review/scripts/scan.sh");
    let status = std::process::Command::new("sh")
        .arg(script)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
}

#[test]
fn lite_skill_does_not_mention_private_pack() {
    let text = read("skill/solidity-contract-review/SKILL.md");
    for name in [
        "pro/solidity-contract-review/",
        "templates/report.md",
        "pro/listing.md",
    ] {
        assert!(!text.contains(name), "lite skill mentions {name}");
    }
}

#[test]
fn readme_has_sections_and_is_short() {
    let text = read("README.md");
    for heading in ["## Install", "## Usage", "## Exit codes"] {
        assert!(text.contains(heading), "README.md lacks {heading}");
    }
    assert!(text.lines().count() <= 70);
}

#[test]
fn docs_files_exist() {
    assert_ne!(read("docs/usage.md"), "");
    assert_ne!(read("docs/rules.md"), "");
}
