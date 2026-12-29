// `scripts/statusline-segment` shows the line kept with no start of the gate it waits for, and never needs a build newer than the one
// present. Where no line may be shown it asks `--cached`; a good build that does not know `--cached` refuses it (exit 2, its usage),
// and the script then runs the plain `lane segment`; a build that answers `--cached` is shown alone, and the plain verb is never run.

use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_gate_core::ci::fixtures::{put, scratch};

use crate::segment::kept;

// The script as checked in, two levels above this crate's `rust/gate`.
fn script() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/statusline-segment")
}

// A stand-in good build under `tools/good/karo-gate`: `--cached` answered by `cached` (its stdout line and exit), the plain verb
// printing `plain line` and leaving a mark it ran.
fn good_build(tools: &Path, cached: &str) {
    let good = tools.join("good");
    std::fs::create_dir_all(&good).unwrap();
    let mark = tools.join("plain-ran");
    karo_gate_core::write_executable(
        &good.join("karo-gate"),
        &format!(
            "#!/bin/sh\ncase \"$*\" in\n'lane segment --cached') {cached} ;;\n'lane segment') touch '{}'; echo 'plain line' ;;\n*) exit 9 ;;\nesac\n",
            mark.display()
        ),
    );
}

// The script run against `tools`, from a copy whose tree is `tools` itself, so that it reads no line of the real repository: its exit
// and stdout.
fn run(tools: &Path) -> (i32, String) {
    run_in(tools, tools)
}

// The script run against `tools` as the tree `tree` holds it: its exit and stdout.
fn run_in(tree: &Path, tools: &Path) -> (i32, String) {
    let copy = tree.join("scripts/statusline-segment");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(&copy, &std::fs::read_to_string(script()).unwrap());
    let done = std::process::Command::new(&copy)
        .env("KARO_TOOLS_DIR", tools)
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
    good_build(
        &tools,
        "echo 'usage: karo-gate lane status|segment'; exit 2",
    );
    assert_eq!(run(&tools), (0, "plain line\n".to_owned()));
}

#[test]
fn a_build_with_cached_shows_its_line_alone() {
    let tools = scratch("statusline-new-build");
    good_build(&tools, "echo 'kept line'");
    assert_eq!(run(&tools), (0, "kept line\n".to_owned()));
    assert!(!tools.join("plain-ran").exists());
}

// A kept line past its age prints nothing (`kept.rs`'s `STALE`), and the script shows nothing either: no blank line, no plain run.
// Asserts STATUS_SEGMENT_KEPT.stale_not_shown.
#[test]
fn an_empty_cached_answer_prints_nothing() {
    let tools = scratch("statusline-stale");
    good_build(&tools, "true");
    assert_eq!(run(&tools), (0, String::new()));
    assert!(!tools.join("plain-ran").exists());
}

// A line kept in the clone at `root`, made `age` seconds ago.
fn keep(root: &Path, line: &str, age: u64) {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let at = now.unwrap().as_secs() - age;
    put(
        root,
        ".git/karo-lane/segment.txt",
        &format!("{line}\n{at}\n"),
    );
}

// A stand-in good build whose `--cached` says `asked`, and whose `--refresh` leaves its process and group ids in `refreshed`.
fn refreshing_build(tools: &Path) {
    let good = tools.join("good");
    std::fs::create_dir_all(&good).unwrap();
    karo_gate_core::write_executable(
        &good.join("karo-gate"),
        &format!(
            "#!/bin/bash\ncase \"$*\" in\n'lane segment --cached') echo asked ;;\n'lane segment --refresh') read -r _ _ _ _ group _ </proc/$$/stat; echo \"$$ $group\" > '{0}/draft'; mv '{0}/draft' '{0}/refreshed' ;;\n*) exit 9 ;;\nesac\n",
            tools.display()
        ),
    );
}

// It catches a redraw that starts the gate and waits for it while a line may be shown, which passes the status line's 0.5 s under load.
// Asserts STATUS_SEGMENT_KEPT.kept_line_shown.
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn a_kept_line_is_shown_without_asking_the_gate_and_an_older_one_starts_a_refresh_beside_it() {
    let dir = scratch("statusline-kept");
    let root = dir.path();
    refreshing_build(root);
    let refreshed = root.join("refreshed");
    keep(root, r"2 builders \ 3 queued", 0);
    let shown = (0, "2 builders \\ 3 queued\n".to_owned());
    assert_eq!(run(root), shown);
    keep(root, r"2 builders \ 3 queued", 60);
    assert!(!refreshed.exists());
    assert_eq!(run(root), shown);
    let twenty = Duration::from_secs(20);
    assert!(karo_base::poll::until(
        twenty,
        Duration::from_millis(20),
        || refreshed.exists()
    ));
    // a process group of its own, so that a kill of the redraw's group leaves it running
    let ids = std::fs::read_to_string(&refreshed).unwrap();
    let (id, group) = ids.trim_end().split_once(' ').unwrap();
    assert_eq!(id, group);
}

// It catches a stale line shown, and a line of a build that kept no time under it taken for a fresh one.
// Asserts STATUS_SEGMENT_KEPT.stale_not_shown.
#[test]
fn a_line_past_stale_or_with_no_time_under_it_is_left_to_the_gate() {
    let dir = scratch("statusline-kept-stale");
    let root = dir.path();
    refreshing_build(root);
    let asked = (0, "asked\n".to_owned());
    keep(root, "ancient", 600);
    assert_eq!(run(root), asked);
    put(root, ".git/karo-lane/segment.txt", "of an older build\n");
    assert_eq!(run(root), asked);
}

// It catches a worktree, the coordinator's own among them, that does not find the line its clone keeps.
// Asserts STATUS_SEGMENT_KEPT.kept_line_shown.
#[test]
fn a_worktree_shows_the_line_its_clone_keeps() {
    let dir = scratch("statusline-kept-worktree");
    let root = dir.path();
    refreshing_build(root);
    keep(root, "the clone's line", 0);
    let tree = root.join("tree");
    let named = format!("gitdir: {}/.git/worktrees/tree\n", root.display());
    put(&tree, ".git", &named);
    assert_eq!(run_in(&tree, root), (0, "the clone's line\n".to_owned()));
}

// The script's two ages are the gate's own.
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
// Asserts STATUS_SEGMENT_KEPT.stale_not_shown.
#[test]
fn the_script_s_ages_are_the_gate_s() {
    let (fresh, stale) = (kept::FRESH.as_secs(), kept::STALE.as_secs());
    let text = std::fs::read_to_string(script()).unwrap();
    assert!(text.contains(&format!("\nfresh={fresh} stale={stale}\n")));
}
