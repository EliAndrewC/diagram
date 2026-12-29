// The project's scans beside the tools' own, and every scan of the table over an empty repository. No case reads the real tree.

use super::{both, cli, Outcome, Scan, SCANS};
use crate::checks::tests::{put, repo};

// Catches the project's own scans left out, their red or their silence taken as clean, and either half's words lost.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn the_project_s_scans_are_asked_beside_the_tools_own() {
    let dir = repo("tree-scans-both");
    let clean: [Scan; 1] = [("a", |_| Vec::new())];
    let red: [Scan; 1] = [("b", |_| vec!["wrong".to_owned()])];
    let own = "tree-scans: all 1 scans clean\n";
    let said = |o: Outcome| (o.code, o.stdout, o.stderr);
    assert_eq!(said(both(&clean, &dir)), (0, own.to_owned(), String::new()));
    let list = karo_project::listed::file("checks");
    let lists = |line: &str| put(&dir, &list, &format!("tree-scans = \"{line}\"\n"));
    lists("echo theirs");
    let green = said(both(&clean, &dir));
    assert_eq!(green, (0, format!("{own}theirs\n"), String::new()));
    assert_eq!(both(&red, &dir).code, 1);
    karo_gate_core::write_executable(&dir.join("red.sh"), "#!/bin/sh\necho bad >&2; exit 1\n");
    lists("./red.sh");
    let (code, _, err) = said(both(&red, &dir));
    let each = err.starts_with("tree-scans: b: wrong\n") && err.ends_with("bad\n");
    assert!(code == 1 && each, "{err}");
    lists("no-such-program");
    let (code, _, err) = said(both(&clean, &dir));
    assert!(code == 1 && err.contains("could not be started"), "{err}");
}

// What `cargo metadata` answers where there is no `rust/Cargo.toml`.
fn no_workspace() -> std::process::Output {
    use std::os::unix::process::ExitStatusExt;
    std::process::Output {
        status: std::process::ExitStatus::from_raw(101 << 8),
        stdout: Vec::new(),
        stderr: b"error: manifest path does not exist\n".to_vec(),
    }
}

// Would catch a scan that is green where it found nothing to read: over a repository with no file, each one that must find something says
// so, and the rest, which refuse only what stands, are green. Asked on this thread, whose `git` is answered from memory as every
// fixture's is, and whose `cargo` is answered here: it finds no workspace.
// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn over_an_empty_repository_only_the_scans_with_nothing_to_find_are_green() {
    let dir = repo("tree-scans-empty");
    let git = karo_os::spawn::answering(None);
    let fixture = git.clone();
    let given = move |cmd: &std::process::Command, input: &str| {
        if cmd.get_program().to_string_lossy().ends_with("cargo") {
            return Some(no_workspace());
        }
        fixture.as_ref().and_then(|answers| answers(cmd, input))
    };
    karo_os::spawn::answering(Some(std::rc::Rc::new(given)));
    let green: Vec<&str> = SCANS
        .iter()
        .filter(|(_, scan)| scan(&dir).is_empty())
        .map(|(name, _)| *name)
        .collect();
    karo_os::spawn::answering(git);
    assert_eq!(
        green,
        [
            "md-links",
            "regex-scans",
            "stale-dirs",
            "task-readers",
            "typed-costs"
        ]
    );
}

#[test]
fn the_command_line_takes_a_root_alone() {
    let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    let here = std::path::Path::new(".");
    assert_eq!(cli(&words(&["--root"]), here).code, 2);
    assert_eq!(cli(&words(&["--all", "x"]), here).code, 2);
}
