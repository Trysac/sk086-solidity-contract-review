//! Reads `.sol` files from disk and reviews them.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::rules::{Finding, analyze};

/// Largest `.sol` file the scanner reads, in bytes.
pub const MAX_FILE_BYTES: u64 = 1_048_576;
/// Largest number of `.sol` files in one scan.
pub const MAX_FILES: usize = 10_000;
/// Deepest directory nesting the scanner walks.
pub const MAX_DEPTH: usize = 32;

fn is_sol(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "sol")
}

fn walk(dir: &Path, depth: usize, files: &mut Vec<PathBuf>) -> Result<(), Error> {
    if depth > MAX_DEPTH {
        return Err(Error::TooDeep);
    }
    let mut entries = fs::read_dir(dir)
        .map_err(|_| Error::Io)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Error::Io)?;
    entries.sort_by_key(fs::DirEntry::path);
    for entry in entries {
        let kind = entry.file_type().map_err(|_| Error::Io)?;
        let path = entry.path();
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if kind.is_dir() && !hidden {
            walk(&path, depth + 1, files)?;
        } else if kind.is_file() && is_sol(&path) {
            if files.len() >= MAX_FILES {
                return Err(Error::TooManyFiles);
            }
            files.push(path);
        }
    }
    Ok(())
}

/// Reviews a `.sol` file, or every `.sol` file below a directory.
///
/// Symbolic links and hidden directories are not followed. The result is sorted, so two runs on
/// the same input are identical.
///
/// # Errors
///
/// Returns [`Error::NotFound`] when the path does not exist, [`Error::TooLarge`],
/// [`Error::TooManyFiles`] or [`Error::TooDeep`] when a limit is exceeded, and [`Error::Io`] when
/// a file cannot be read.
pub fn scan_path(path: &Path) -> Result<Vec<Finding>, Error> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        if e.kind() == ErrorKind::NotFound {
            Error::NotFound
        } else {
            Error::Io
        }
    })?;
    let mut files = Vec::new();
    if meta.is_dir() {
        walk(path, 0, &mut files)?;
    } else if meta.is_file() && is_sol(path) {
        files.push(path.to_path_buf());
    }
    files.sort();
    let mut out = Vec::new();
    for file in &files {
        let len = fs::metadata(file).map_err(|_| Error::Io)?.len();
        if len > MAX_FILE_BYTES {
            return Err(Error::TooLarge);
        }
        let bytes = fs::read(file).map_err(|_| Error::Io)?;
        let text = String::from_utf8_lossy(&bytes);
        let name = file.to_string_lossy().replace('\\', "/");
        out.extend(analyze(&text, &name)?);
    }
    out.sort();
    Ok(out)
}
