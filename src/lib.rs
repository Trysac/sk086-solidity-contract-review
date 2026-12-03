// The README is the crate documentation, so its usage example is rendered with the crate docs.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

pub mod cli;
pub mod error;
mod lexer;
pub mod report;
pub mod rules;
pub mod scan;

pub use error::Error;
