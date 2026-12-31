//! A library without a binary
//!
//! Add the crate-level overview here: what the library offers and a short
//! usage example, which `mise run test:doc` then runs as a doc test.

// miette's `Diagnostic` payloads carry source text and spans, which puts most
// error variants past clippy's 128-byte `Result` threshold. The lint is right
// about the cost and wrong about the trade: a large error that says what to do
// beats a small one that does not.
#![allow(clippy::result_large_err)]
#![warn(missing_docs)]

pub mod error;

pub use error::{Error, Result};

/// Run the thing.
///
/// # Errors
///
/// Returns [`Error`] when there is nothing to do.
pub fn run() -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_with_nothing_to_do_succeeds() {
        assert!(run().is_ok());
    }
}
