// The reviews' shared fixtures: a scratch git repository with the tools the reviews ask by command stubbed (the gate wrapper, the
// finished-run probe, the engine key), its features and event log; and the branch layout of a test world (`layout`).
// NAMES MAIN: a test's own repository

mod layout;

pub use layout::{coordinator_of, name_coordinator};

use karo_gate_core::ci::fixtures::task_files;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};

use serde_json::json;

// A fresh directory for one test.
pub fn dir(name: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = karo_os::tempdir::TempDir::new(&format!("gate-reviews-{name}"));
    let root = std::fs::canonicalize(&d).unwrap();
    d.hold(root)
}

// `sh -c cmd` in `root`, which must succeed.
pub fn sh(root: &Path, cmd: &str) {
    let o = Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .current_dir(root)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{cmd}: {said}");
}

// Write `text` to `root/rel`, its directories made.
pub fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

// `git <args>` in `root`, which must succeed: answered from memory where the test holds a repository there ([`held`]), else started, directly
// and not through `sh`, since a shell's start is a third of a commit's cost.
fn git_ok(root: &Path, args: &[&str]) {
    let o = karo_os::spawn::output(Command::new("git").args(args).current_dir(root)).unwrap();
    let said = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "git {args:?}: {said}");
}

// A linked worktree of `root` at its HEAD, `<root>/linked`, as a builder's pool tree is one of the clone.
pub fn linked(root: &Path) -> PathBuf {
    let wt = root.join("linked");
    git_ok(root, &["worktree", "add", "-q", "--detach", "linked"]);
    wt
}

// The directories `rels` of `root`, gone.
pub fn cleared(root: &Path, rels: &[&str]) {
    for rel in rels {
        std::fs::remove_dir_all(root.join(rel)).unwrap();
    }
}

// Commit everything in `root`.
pub fn commit(root: &Path, msg: &str) {
    git_ok(root, &["add", "-A"]);
    git_ok(root, &["commit", "-q", "--allow-empty", "-m", msg]);
}

// The stubs of what the reviews ask by command: the gate wrapper (`stamp --fresh` green while `.git/green` exists; `check spec-lint
// --figure-pattern` a figure with `s` or `px`; the engines' paths) and the finished-run probe (`.git/live`'s lines; exit 1 with nothing
// on stdout while `.git/probe-dead` exists, as the real one fails open with no guard binary), and the Makefile's engine key.
pub fn tools(root: &Path) {
    // written by `install`, another process, never by this one: a script this process writes while another test thread forks is held open
    // by that child until its exec, and running it then fails `Text file busy`, which `gate_state` reads as a red gate
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    karo_gate_core::write_executable(
        &root.join("scripts/gates/karo-gate.sh"),
        "#!/bin/sh\nd=$(dirname \"$0\")/../..\ng=\"$d/.git\"\n[ -f \"$g\" ] && read -r _ g < \"$g\"\ncase \"$1\" in hamlet|building-maps) [ -f \"$g/stale-$1\" ] && exit 1; echo \"$(cd \"$g\" && pwd)/engine.bin\"; exit 0;; esac\nif [ \"$1\" = check ]; then [ -f \"$d/.git/no-pattern\" ] && { echo no pattern >&2; exit 1; }; echo '(?<![\\w.])\\d[\\d,]*(?:\\.\\d+)?\\s*(?:px|s)(?![\\w-])'; exit 0; fi\n[ -f .git/green ]\n",
    );
    put(
        root,
        "scripts/hooks/finished-run-hooks.sh",
        "[ -f \"$2/.git/probe-dead\" ] && exit 1\ncat \"$2/.git/live\" 2>/dev/null\nexit 0\n",
    );
    put(
        root,
        "Makefile",
        "engine-key:\n\t@cat .git/key 2>/dev/null || true\n",
    );
}

// The repository `root`'s own steps, each `git ...` joined by ` && `, a word with a space in it in single quotes: a repository held in
// memory (`karo_os::testkit::git`), which the first `git init` of a thread makes.
pub fn gits(root: &Path, steps: &str) {
    for step in steps.split(" && ") {
        let parts = step.split('\'').enumerate();
        let words = parts.flat_map(|(i, part)| match i % 2 {
            0 => part.split_whitespace().collect(),
            _ => vec![part],
        });
        let words: Vec<&str> = words.collect();
        assert_eq!(words[0], "git", "{step}");
        let said = karo_os::testkit::git::run(&root.to_string_lossy(), &words[1..]);
        assert_eq!(said.code, 0, "{step}: {}", said.err);
    }
}

// A repository at `root` held in memory, no process started for it nor for what is asked of it: `git`'s questions are answered from its
// values, a commit lock is free, and the gate's launcher, which stands in no such tree, names the engines' binaries as [`tools`]' stub
// does.
pub fn held(root: &Path) {
    let top = root.to_path_buf();
    let answers = move |cmd: &Command, _: &str| {
        // gone with its test, so that a later test of the same thread meets nothing of it
        if !top.exists() {
            return None;
        }
        let program = Path::new(cmd.get_program());
        if program == Path::new("flock") {
            return Some(answer(0, String::new()));
        }
        if !program.ends_with("scripts/gates/karo-gate.sh") || program.exists() {
            return None;
        }
        let engine = cmd.get_args().next()?.to_string_lossy().into_owned();
        let own = karo_text::layout::own_git_dir(program.ancestors().nth(3)?);
        Some(if own.join(format!("stale-{engine}")).exists() {
            answer(1, String::new())
        } else {
            answer(0, format!("{}\n", own.join("engine.bin").display()))
        })
    };
    karo_os::spawn::answering(Some(std::rc::Rc::new(answers)));
    gits(
        root,
        "git init -q && git config user.email t@t && git config user.name 'T Tester'",
    );
}

// A program's answer: its exit and what it printed.
fn answer(code: i32, out: String) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.into(),
        stderr: Vec::new(),
    }
}

// What the git of a scratch repository does not track: the stubbed tools and what a map's drawing leaves.
const UNTRACKED: &str = "scripts/\nMakefile\n.gencache/\n*.driver.json\n";

// A repository held in memory ([`held`]) with one commit, `origin/main` at it.
pub fn repo(name: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = dir(name);
    held(&d);
    put(&d, ".git/info/exclude", UNTRACKED);
    gits(
        &d,
        "git commit -q --allow-empty -m base && git update-ref refs/remotes/origin/main HEAD",
    );
    // the main checkout of the develop branch layout: the registry names the coordinator's tree, so the resolver gives the checkout as
    // its own main, with no mirror
    coordinator_of(&d);
    d
}

// [`repo`] on the real `git`, with the stubbed tools (untracked), for a module's `e2e` tests. It starts git as few times as it can: the
// identity is written into the repository's config, and `origin/main` as its ref file, in process.
pub fn real_repo(name: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = dir(name);
    git_ok(&d, &["init", "-q"]);
    let config = d.join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("[user]\n\temail = t@t\n\tname = T Tester\n");
    std::fs::write(&config, text).unwrap();
    git_ok(&d, &["commit", "-q", "--allow-empty", "-m", "base"]);
    let head = std::fs::read_to_string(d.join(".git/HEAD")).unwrap();
    let branch = head.trim().strip_prefix("ref: ").unwrap().to_owned();
    let id = std::fs::read_to_string(d.join(".git").join(branch)).unwrap();
    put(&d, ".git/refs/remotes/origin/main", &id);
    put(&d, ".git/info/exclude", UNTRACKED);
    tools(&d);
    coordinator_of(&d);
    d
}

// The clone's world by its files alone, no `git` started: a scratch directory whose `.git` holds the registry, the develop branch
// layout's as [`repo`]'s is; the readings that take a command are handed in (`readings::tests::stub` of `karo_maps_reviews`).
pub fn bare(name: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = dir(name);
    std::fs::create_dir_all(d.join(".git")).unwrap();
    coordinator_of(&d);
    d
}

// A linked worktree of `root` by its files alone, `<root>/linked`: its `.git` file names its git directory, whose `commondir` names the
// clone's, as `git worktree add` writes both.
pub fn linked_files(root: &Path) -> PathBuf {
    linked_at(root, &root.join("linked"));
    root.join("linked")
}

// [`linked_files`] with its top at `tree`.
pub fn linked_at(root: &Path, tree: &Path) {
    let own = root.join(".git/worktrees/linked");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
}

// The feature `.tooling/feature.json` names, with a spec and these tasks.
pub fn feature(root: &Path, name: &str, tasks: &str) {
    put(
        root,
        &format!("specs/open/features/{name}/spec.md"),
        "# x\n\n**Status**: Draft\n",
    );
    task_files(&root.join(format!("specs/open/features/{name}")), tasks);
    put(
        root,
        ".tooling/feature.json",
        &json!({"feature_directory": format!("specs/open/features/{name}")}).to_string(),
    );
}

// The clone's started task (`make task-start F=<feature> T=<task>`): its mark in the git common directory, as `task_start.rs` writes it.
pub fn started(root: &Path, feature: &str, task: &str) {
    // the tree's own mark, as `make task-start` writes it, and its only one: a second would leave two tasks started
    unstarted(root);
    karo_records::features::marks::write(
        &root.join(".git"),
        root,
        json!({"feature": feature, "task": task}),
        "2026-12-06T00:00:00Z",
    )
    .unwrap();
}

// No task started in `root`: every mark gone.
pub fn unstarted(root: &Path) {
    let marks = root.join(".git").join(karo_records::features::marks::DIR);
    if marks.exists() {
        std::fs::remove_dir_all(marks).unwrap();
    }
}

// The feature's event log: one event a row, `(seconds ago, ev, gm)`.
pub fn events(root: &Path, feature: &str, rows: &[(i64, &str, bool)]) {
    let now = karo_os::iso::now();
    let lines: String = rows
        .iter()
        .map(|(ago, ev, gm)| {
            #[expect(clippy::cast_precision_loss, reason = "a test's few seconds")]
            let at = now - *ago as f64;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "an epoch time past the epoch fits"
            )]
            let secs = at as u64;
            let (year, month, day, hour, minute, second) =
                karo_os::log::civil(secs);
            let mut e =
                json!({"t": format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"), "ev": ev});
            if *gm {
                e["gm"] = json!(true);
            }
            e.to_string() + "\n"
        })
        .collect();
    put(root, &format!(".git/karo-events/{feature}.jsonl"), &lines);
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
