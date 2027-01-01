//! The bx binary.

#![allow(clippy::result_large_err)]

use std::ffi::OsString;
use std::process::ExitCode;

use clap::{Arg, ArgAction, CommandFactory, Parser};
use console_colors::{Stream, detect_stream, set_color_choice};
use miette_console::ConsoleHandler;

mod cli;
mod error;

use cli::{Cli, Command};
use error::Result;

fn main() -> ExitCode {
    let args = parse_cli();
    // Before any detection, so that everything the program prints follows it.
    set_color_choice(color_choice(args.color));

    let verbose = args.verbose > 0 || std::env::var_os("RUST_BACKTRACE").is_some();
    install_diagnostic_handler(verbose);

    let result = match args.command {
        Command::Run => run(),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Rendered here rather than returned as `miette::Result`, so the
            // exit code is chosen explicitly instead of inherited from
            // whatever the report wrapper decides.
            eprintln!("{:?}", miette::Report::new(error));
            ExitCode::FAILURE
        }
    }
}

/// Run the thing.
///
/// Private: this crate has no library, so the logic lives beside `main` and
/// nothing outside the binary can call it.
fn run() -> Result<()> {
    Ok(())
}

/// Parse the arguments, or print the help or error from clap and exit.
fn parse_cli() -> Cli {
    let argv: Vec<_> = std::env::args_os().collect();
    Cli::try_parse_from(&argv).unwrap_or_else(|message| {
        set_color_choice(color_choice(requested_color(&argv)));
        // Clap has one color setting for both streams, but help goes to stdout
        // and errors go to stderr. Checking the wrong one would put escape codes
        // in a file when only the other is a terminal.
        let stream = if message.use_stderr() {
            Stream::Stderr
        } else {
            Stream::Stdout
        };
        let color = if detect_stream(stream).has_color() {
            clap::ColorChoice::Always
        } else {
            clap::ColorChoice::Never
        };
        // Parsed again, because a message keeps the color setting of the command
        // that produced it.
        match Cli::command().color(color).try_get_matches_from(&argv) {
            Err(message) => message.exit(),
            // The same arguments fail again, but the types do not say so.
            Ok(_) => message.exit(),
        }
    })
}

/// The value of `--color` in arguments that did not produce a [`Cli`].
fn requested_color(argv: &[OsString]) -> clap::ColorChoice {
    // Parsed by clap rather than searched for, so that the value of another
    // option or an argument after `--` is never read as `--color`. Help and
    // version become plain flags: `ignore_errors` does not stop them from ending
    // the parsing early.
    Cli::command()
        .ignore_errors(true)
        .disable_help_subcommand(true)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("probe_help")
                .short('h')
                .long("help")
                .global(true)
                .action(ArgAction::Count),
        )
        .arg(
            Arg::new("probe_version")
                .short('V')
                .long("version")
                .action(ArgAction::Count),
        )
        .get_matches_from(argv)
        .get_one("color")
        .copied()
        .unwrap_or(clap::ColorChoice::Auto)
}

/// Convert the value of `--color` for `console-colors`.
fn color_choice(choice: clap::ColorChoice) -> console_colors::ColorChoice {
    match choice {
        clap::ColorChoice::Auto => console_colors::ColorChoice::Auto,
        clap::ColorChoice::Always => console_colors::ColorChoice::Always,
        clap::ColorChoice::Never => console_colors::ColorChoice::Never,
    }
}

/// Install the handler that renders miette's diagnostics.
///
/// `--verbose` (or `RUST_BACKTRACE`, so a bug report already carries it)
/// prints the full cause chain; otherwise only the primary diagnostic
/// shows, since a source error the user did not ask for is noise more
/// often than it is the answer. The handler detects color with
/// `console-colors`, so it follows `--color`, then `NO_COLOR`, `FORCE_COLOR`
/// and `TERM=dumb`, like `--help` does.
fn install_diagnostic_handler(verbose: bool) {
    // Installing only fails when a handler already exists, and `main` calls
    // this once, before any report is created.
    let _ = ConsoleHandler::builder().causes(verbose).build().install();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_with_nothing_to_do_succeeds() {
        assert!(run().is_ok());
    }
}
