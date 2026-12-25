// `scripts/take-tip.sh`'s tests: the coordinator's tree takes a tip with its uncommitted work kept, run by
// `scripts/sync-with-main.sh`'s `sync-in` where `git pull` would stop on a dirty sectioned file. Each shape a tree and a tip come
// to by ordinary work is taken - the review ledger's rows written on both sides, plan.md and tasks.md after the same landing, an
// archived section beside the tree's new ones, an archive mark the tree changed only by a blank line; only a piece both sides
// changed otherwise gives up, named, nothing moved. The crate's `Cargo.toml` declares that its tests read the script.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::put;

use super::tests::has;

mod e2e;

// `scripts/take-tip.sh` itself, from the tree this crate is built in: the script is the code tested, over fixture trees.
fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/take-tip.sh")
}

// A shell line in `cwd`, its stdout; it must succeed.
fn sh(cwd: &Path, line: &str) -> String {
    let out = std::process::Command::new("bash")
        .args(["-c", line])
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{line}: {err}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// The stub gate's answer to the lookup (`find --paths`): each path of a feature on stdin as its name, directory and file.
const FIND: &str = "if [ \"$1\" = find ]; then sed -nE 's#^(specs[/]((open|closed)/features/)?([^/]+))/(.+)$#\\4\\t\\1\\t\\5#p'; exit; fi";

// A bare origin, the coordinator's tree `c` and another clone `o` that pushes the tip; each `(rel, text)` of `base` committed and
// pushed from the main checkout before `o` clones it. The develop branch layout: `c` is the linked tree
// `diagram/.worktrees/coordinator` of the main checkout `diagram`, whose `.git` is the common directory, and the pool's registry
// names it the coordinator's, where sync-in runs the take. The origin is named by its absolute path, which a linked tree's fetch
// reads from where it stands.
fn world(tag: &str, base: &[(&str, &str)]) -> (l7r_base::tempdir::TempDir, PathBuf, PathBuf) {
    let dir = l7r_gate_core::ci::fixtures::scratch(tag);
    let (m, o) = (dir.join("diagram"), dir.join("o"));
    let c = m.join(".worktrees/coordinator");
    // the checkout's own identity, so that the take's `git commit-tree` does not read the machine's `~/.gitconfig`
    sh(&dir, "git init -q --bare -b main origin.git && git init -q -b main diagram && git -C diagram config user.name t && git -C diagram config user.email t@t");
    // its gate, which answers the lookup alone: not executable, so no archive merge is asked of it
    put(
        &m,
        "scripts/gates/l7r-gate.sh",
        &format!("{FIND}\nexit 1\n"),
    );
    for (rel, text) in base {
        put(&m, rel, text);
    }
    sh(&m, "printf '.worktrees/\\n' > .git/info/exclude && git add -A && git commit -qm base && git remote add origin \"$(cd .. && pwd)/origin.git\" && git push -q origin HEAD:main 2>/dev/null && git worktree add -q --detach .worktrees/coordinator");
    let registry = format!(
        "{{\"trees\": [{{\"tree\": \"{}\", \"feature\": \"\", \"tasks\": [\"coordinator\"], \"since\": \"\"}}]}}\n",
        c.display()
    );
    std::fs::write(m.join(".git/builder-pool.json"), registry).unwrap();
    sh(&dir, "git clone -q origin.git o && git -C o config user.name t && git -C o config user.email t@t");
    (dir, c, o)
}

// The tip: each `(rel, text)` written in `o`, committed and pushed, then fetched by `c`; its sha.
fn tip(c: &Path, o: &Path, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(o, rel, text);
    }
    sh(
        o,
        "git add -A && git commit -qm tip && git push -q origin HEAD:main 2>/dev/null",
    );
    sh(c, "git fetch -q origin");
    sh(o, "git rev-parse HEAD")
}

// The script run from the tree: (its exit, its stdout and stderr together).
fn take(c: &Path, args: &[&str]) -> (i32, String) {
    let out = std::process::Command::new("bash")
        .arg(script())
        .args(args)
        .current_dir(c)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

// `rel` of the tree.
fn read(c: &Path, rel: &str) -> String {
    std::fs::read_to_string(c.join(rel)).unwrap()
}

// `text`'s lines but its blank ones.
fn unblank(text: &str) -> Vec<&str> {
    text.lines().filter(|l| !l.trim().is_empty()).collect()
}

// The line the tick leaves where T1's section was (the archive mark of `rust/gate/crates/plan/src/plan/sections.rs`).
const MARK: &str =
    "<!-- plan-archive: T1 to T1 moved to plan-done.md, 2026-11-21 (feature 375 FR-044) -->\n";

// The ledger's table head: ten cells, as `settle::COLUMNS` reads a measured row.
const HEAD: &str = "| date | check | subject | verdict | reply | found | fix | applied | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";

// A measured ledger row of the pass `check` with the wall time `wall`, its `applied or filed as` cell `at`.
fn row(check: &str, wall: &str, at: &str) -> String {
    format!("| 2026-11-21 | {check} | MODE 4: PLAN REVIEW | CLEAR | words | nothing | - | applied or filed as {at} records | {wall} | 1k in (0k cached) / 1k out |\n")
}
