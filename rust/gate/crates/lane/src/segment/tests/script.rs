//! 470 T163: `scripts/statusline-segment` never needs a build newer than the one present - a good build from before 470 T162
//! refuses `--cached` (exit 2, its usage), and the script then runs the plain `lane segment`; a build that answers `--cached` is
//! shown alone, the plain verb never run.

use std::path::Path;

use l7r_gate_core::ci::fixtures::scratch;

/// The script as checked in, two levels above this crate's `rust/gate`.
fn script() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/statusline-segment")
}

/// A stand-in good build under `tools/good/l7r-gate`: `--cached` answered by `cached` (its stdout line and exit), the plain verb
/// printing `plain line` and leaving a mark it ran.
fn good_build(tools: &Path, cached: &str) {
    let good = tools.join("good");
    std::fs::create_dir_all(&good).unwrap();
    let mark = tools.join("plain-ran");
    l7r_gate_core::write_executable(
        &good.join("l7r-gate"),
        &format!(
            "#!/bin/sh\ncase \"$*\" in\n'lane segment --cached') {cached} ;;\n'lane segment') touch '{}'; echo 'plain line' ;;\n*) exit 9 ;;\nesac\n",
            mark.display()
        ),
    );
}

/// The script run against `tools`: its exit and stdout.
fn run(tools: &Path) -> (i32, String) {
    let done = std::process::Command::new(script())
        .env("L7R_TOOLS_DIR", tools)
        .output()
        .unwrap();
    (
        done.status.code().unwrap(),
        String::from_utf8_lossy(&done.stdout).into_owned(),
    )
}

#[test]
fn a_build_before_cached_falls_back_to_the_plain_segment() {
    let tools = scratch("statusline-old-build");
    good_build(&tools, "echo 'usage: l7r-gate lane status|segment'; exit 2");
    assert_eq!(run(&tools), (0, "plain line\n".to_owned()));
}

#[test]
fn a_build_with_cached_shows_its_line_alone() {
    let tools = scratch("statusline-new-build");
    good_build(&tools, "echo 'kept line'");
    assert_eq!(run(&tools), (0, "kept line\n".to_owned()));
    assert!(!tools.join("plain-ran").exists());
}

/// A kept line past its age prints nothing (`kept.rs`'s `STALE`), and the script shows nothing either: no blank line, no plain run.
#[test]
fn an_empty_cached_answer_prints_nothing() {
    let tools = scratch("statusline-stale");
    good_build(&tools, "true");
    assert_eq!(run(&tools), (0, String::new()));
    assert!(!tools.join("plain-ran").exists());
}
