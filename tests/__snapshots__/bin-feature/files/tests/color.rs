//! When the output of the gated-example binary has color.
//!
//! Every stream is captured here, so none of them is a terminal.

// Cargo does not build the binary without this feature.
#![cfg(feature = "cli")]

use std::process::{Command, Output};

/// Run the binary with only the given color variables set.
fn run(args: &[&str], variables: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gated-example"));
    // CI and developers set these, which would change the results.
    for name in ["NO_COLOR", "FORCE_COLOR", "CLICOLOR_FORCE", "CLICOLOR"] {
        command.env_remove(name);
    }
    command
        .args(args)
        .envs(variables.iter().copied())
        .output()
        .expect("the binary runs")
}

fn has_color(output: &[u8]) -> bool {
    assert!(!output.is_empty(), "nothing was printed");
    output.contains(&b'\x1b')
}

#[test]
fn redirected_help_has_no_color() {
    assert!(!has_color(&run(&["--help"], &[]).stdout));
}

#[test]
fn help_follows_the_color_variables() {
    let force = ("FORCE_COLOR", "1");
    assert!(has_color(&run(&["--help"], &[force]).stdout));
    assert!(!has_color(
        &run(&["--help"], &[force, ("NO_COLOR", "1")]).stdout
    ));
}

#[test]
fn color_always_colors_redirected_help() {
    for args in [
        ["--color", "always", "--help"],
        ["--help", "--color", "always"],
    ] {
        let output = run(&args, &[("NO_COLOR", "1")]);
        assert!(has_color(&output.stdout), "{args:?}");
    }
}

#[test]
fn color_never_wins_over_force_color() {
    let output = run(&["--color", "never", "--help"], &[("FORCE_COLOR", "1")]);
    assert!(!has_color(&output.stdout));
}

#[test]
fn argument_errors_follow_the_color_option() {
    let always = run(&["--color=always", "--unknown"], &[]);
    assert!(!always.status.success());
    assert!(has_color(&always.stderr));

    let never = run(&["--color=never", "--unknown"], &[("FORCE_COLOR", "1")]);
    assert!(!never.status.success());
    assert!(!has_color(&never.stderr));
}
