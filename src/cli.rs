//! Command line handling for `sol-review scan <path> [--format json|md]`.

use std::io::Write;
use std::path::Path;

use crate::error::Error;
use crate::report::{Format, render};
use crate::scan::scan_path;

const USAGE: &str = "usage: sol-review scan <path> [--format json|md]";

/// A parsed command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// File or directory to scan.
    pub path: String,
    /// Output format; Markdown by default.
    pub format: Format,
}

fn parse_format(value: &str) -> Result<Format, Error> {
    match value {
        "json" => Ok(Format::Json),
        "md" => Ok(Format::Md),
        _ => Err(Error::usage("format must be json or md")),
    }
}

/// Parses the arguments that follow the program name.
///
/// # Errors
///
/// Returns [`Error::Usage`] for a missing command, an unknown option, a bad format or a wrong
/// number of paths.
pub fn parse_args(args: &[String]) -> Result<Options, Error> {
    let mut iter = args.iter();
    if iter.next().map(String::as_str) != Some("scan") {
        return Err(Error::usage("expected the scan command"));
    }
    let mut path: Option<String> = None;
    let mut format = Format::Md;
    while let Some(arg) = iter.next() {
        if arg == "--format" {
            let value = iter
                .next()
                .ok_or_else(|| Error::usage("--format needs a value"))?;
            format = parse_format(value)?;
        } else if let Some(value) = arg.strip_prefix("--format=") {
            format = parse_format(value)?;
        } else if arg.starts_with('-') {
            return Err(Error::usage(&format!("unknown option {arg}")));
        } else if path.is_some() {
            return Err(Error::usage("only one path is accepted"));
        } else {
            path = Some(arg.clone());
        }
    }
    let path = path.ok_or_else(|| Error::usage("a path is required"))?;
    Ok(Options { path, format })
}

fn fail<E: Write>(err: &mut E, error: &Error, show_usage: bool) -> i32 {
    let _ = writeln!(err, "error [{}]: {error}", error.code());
    if show_usage {
        let _ = writeln!(err, "{USAGE}");
    }
    2
}

/// Runs the CLI and returns the exit code: 0 without findings, 1 with findings, 2 on an error.
pub fn run<W: Write, E: Write>(args: &[String], out: &mut W, err: &mut E) -> i32 {
    let options = match parse_args(args) {
        Ok(options) => options,
        Err(error) => return fail(err, &error, true),
    };
    let findings = match scan_path(Path::new(&options.path)) {
        Ok(findings) => findings,
        Err(error) => return fail(err, &error, false),
    };
    let text = render(&findings, options.format);
    if out.write_all(text.as_bytes()).is_err() {
        return 2;
    }
    i32::from(!findings.is_empty())
}
