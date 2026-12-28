// The runner over seeded scans, and every scan of the table over an empty repository. No case reads the real tree.

use super::{cli, run, told, Outcome, Scan, SCANS};
use crate::checks::tests::repo;

fn clean(_: &std::path::Path) -> Vec<String> {
    Vec::new()
}

fn red(_: &std::path::Path) -> Vec<String> {
    vec!["a dead link".to_owned(), "another".to_owned()]
}

fn falls(_: &std::path::Path) -> Vec<String> {
    panic!("seeded")
}

// Would catch a red scan passed over, or one that fell counted as clean.
#[test]
fn a_red_scan_and_one_that_panicked_are_named_and_the_clean_are_counted() {
    let at = std::path::Path::new("/none");
    let two: [Scan; 2] = [("a", clean), ("b", clean)];
    let green = run(&two, at);
    assert_eq!(
        (green.code, green.stdout.as_str()),
        (0, "tree-scans: all 2 scans clean\n")
    );
    let three: [Scan; 3] = [("a", clean), ("b", red), ("c", falls)];
    let Outcome { stderr, code, .. } = run(&three, at);
    assert_eq!(code, 1);
    assert_eq!(stderr, "tree-scans: b: a dead link\ntree-scans: b: another\ntree-scans: c: the scan panicked; its words are above\ntree-scans: 2 of 3 scans red: b, c\n");
}

#[test]
fn another_tool_s_refusal_is_a_problem_and_so_is_one_that_cannot_run() {
    assert!(told(Ok::<_, String>((0, "fine".to_owned()))).is_empty());
    assert_eq!(told(Ok::<_, String>((1, "stale\n".to_owned()))), ["stale"]);
    assert_eq!(told(Err("gone")), ["it cannot be asked: gone"]);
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
    let git = l7r_os::spawn::answering(None);
    let fixture = git.clone();
    let given = move |cmd: &std::process::Command, input: &str| {
        if cmd.get_program().to_string_lossy().ends_with("cargo") {
            return Some(no_workspace());
        }
        fixture.as_ref().and_then(|answers| answers(cmd, input))
    };
    l7r_os::spawn::answering(Some(std::rc::Rc::new(given)));
    let green: Vec<&str> = SCANS
        .iter()
        .filter(|(_, scan)| scan(&dir).is_empty())
        .map(|(name, _)| *name)
        .collect();
    l7r_os::spawn::answering(git);
    assert_eq!(
        green,
        [
            "item-labels",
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
