//! Typed errors with stable machine-readable codes.

use std::fmt;

/// Every failure of the library; see [`Error::code`] for the stable identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The command line is invalid.
    Usage(String),
    /// The scanned path does not exist.
    NotFound,
    /// A file or directory could not be read.
    Io,
    /// A source file is larger than the size limit.
    TooLarge,
    /// The directory holds more `.sol` files than the limit.
    TooManyFiles,
    /// The directory tree is nested deeper than the limit.
    TooDeep,
}

impl Error {
    pub(crate) fn usage(message: &str) -> Self {
        Self::Usage(message.chars().take(120).collect())
    }

    /// Stable machine-readable code of the error.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Usage(_) => "usage",
            Self::NotFound => "not_found",
            Self::Io => "io",
            Self::TooLarge => "file_too_large",
            Self::TooManyFiles => "too_many_files",
            Self::TooDeep => "too_deep",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => f.write_str(message),
            Self::NotFound => f.write_str("path not found"),
            Self::Io => f.write_str("could not read an input file"),
            Self::TooLarge => f.write_str("source file exceeds the size limit"),
            Self::TooManyFiles => f.write_str("too many .sol files"),
            Self::TooDeep => f.write_str("directory tree is too deep"),
        }
    }
}

impl std::error::Error for Error {}
