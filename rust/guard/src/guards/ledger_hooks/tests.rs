//! The decider over a real tree: the lint and the cost run in process (`shared::ledger`), the gate's `reviews ledger-owed` is a `bash`
//! stand-in printing a file's words (`tests/hooks/test-ledger-hooks.sh`, replayed through the shim, is the verdict).

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{commit_root, decide, judge, stages_ledger, Ctx};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::tool::ask;

const HEAD: &str = "## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";
const GOOD: &str = "| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - | 412 s | 3100k in (2900k cached) / 4.2k out |";
const SHORT: &str =
    "| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - | ~7 min | lots |";
/// A whole row short of its cost cells, which `AGENT=` closes.
const OPEN: &str = "| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - |";

fn git(dir: &str, args: &[&str]) {
    let all: Vec<&str> = [
        "-C",
        dir,
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ]
    .into_iter()
    .chain(args.iter().copied())
    .collect();
    assert!(ask(Path::new("/"), "git", &all, "").ok());
}

/// A repository with a whole ledger, a tree whose gate wrapper prints a file's words as the owed report, and a projects directory where
/// agent `a1` has a transcript.
fn world(tag: &str) -> (crate::shared::tempdir::TempDir, String, PathBuf) {
    crate::shared::log::quiet();
    let d = crate::shared::tempdir::TempDir::new(&format!("guard-ledger-{tag}"));
    let repo = d.join("repo");
    let gates = d.join("tree/scripts/gates");
    let subagents = d.join("projects/p/s/subagents");
    for dir in [
        &repo.join("dev"),
        &repo.join("docs/records/review-ledger"),
        &gates,
        &subagents,
    ] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let at = repo.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    std::fs::write(
        repo.join("docs/records/review-ledger/2026-10.md"),
        format!("{HEAD}{GOOD}\n"),
    )
    .unwrap();
    std::fs::write(repo.join("other.md"), "x\n").unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    std::fs::write(
        gates.join("l7r-gate.sh"),
        format!("cat {}/owed 2>/dev/null\n", d.display()),
    )
    .unwrap();
    let stamps = [
        json!({"timestamp": "2026-10-10T00:00:00Z"}),
        json!({"requestId": "r", "message": {"usage": {"input_tokens": 1000, "output_tokens": 500}}, "timestamp": "2026-10-10T00:01:20Z"}),
    ];
    let body: Vec<String> = stamps.iter().map(ToString::to_string).collect();
    std::fs::write(subagents.join("agent-a1.jsonl"), body.join("\n")).unwrap();
    std::fs::write(subagents.join("agent-bad.jsonl"), "[1]\n").unwrap();
    let tree = d.join("tree");
    (d, at, tree)
}

fn ctx(at: &str, tree: &Path) -> Ctx {
    Ctx {
        here: PathBuf::from(at),
        tree: tree.to_path_buf(),
        projects: tree.parent().unwrap().join("projects"),
    }
}

fn run(cmd: &str, at: &str, tree: &Path) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}}),
    };
    judge(&e, &Session::from_input(&e.input), &ctx(at, tree))
}

fn short(at: &str) {
    std::fs::write(
        format!("{at}/docs/records/review-ledger/2026-10.md"),
        format!("{HEAD}{SHORT}\n"),
    )
    .unwrap();
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn the_commit_is_found_among_a_commands_words() {
    assert_eq!(commit_root("git commit -m x").as_deref(), Some("."));
    assert_eq!(
        commit_root("git -C /x -c a=b --no-pager commit").as_deref(),
        Some("/x")
    );
    assert_eq!(commit_root("git status && git -C"), None);
    assert_eq!(commit_root("git -c"), None);
    assert_eq!(commit_root("echo 'git commit"), None);
    assert_eq!(commit_root("grep -n 'git commit' f"), None);
}

#[test]
fn a_staged_short_row_is_refused_and_named() {
    let (_dir, at, tree) = world("short");
    short(&at);
    git(&at, &["add", "docs/records/review-ledger/2026-10.md"]);
    let got = run("git commit -m rows", &at, &tree);
    assert!(
        refused(&got, "2026-10.md line 5: the cost cells") && refused(&got, "make review-cost")
    );
    assert!(refused(
        &run(&format!("git -C {at} commit -m rows"), "/", &tree),
        "row short of a cell"
    ));
}

#[test]
fn what_the_commit_takes_counts_as_staged() {
    let (_dir, at, tree) = world("takes");
    short(&at);
    assert!(run("git commit -m rows", &at, &tree).is_empty());
    assert!(refused(
        &run("git commit -am rows", &at, &tree),
        "row short"
    ));
    assert!(refused(
        &run("git commit --all -m rows", &at, &tree),
        "row short"
    ));
    assert!(refused(
        &run(
            "git add docs/records/review-ledger && git commit -m rows",
            &at,
            &tree
        ),
        "row short"
    ));
    assert!(refused(
        &run("git add docs/ && git commit -m rows", &at, &tree),
        "row short"
    ));
    assert!(run("git add other.md && git commit -m other", &at, &tree).is_empty());
}

#[test]
fn a_row_the_command_appends_is_judged_with_the_ledger() {
    let (_dir, at, tree) = world("append");
    let append = format!(
        "make append FILE=docs/records/review-ledger.md LINE=\"{SHORT}\" && git add dev && git commit -m row"
    );
    assert!(refused(&run(&append, &at, &tree), "row short"));
    assert!(run(
        &format!("make append FILE=docs/records/review-ledger/ LINE=\"{GOOD}\" && git add dev && git commit -m row"),
        &at,
        &tree
    )
    .is_empty());
    assert!(run(
        "make append FILE=other.md LINE=\"SHORT\" && git commit -am x",
        &at,
        &tree
    )
    .is_empty());
    assert!(run(
        "make append FILE=docs/records/review-ledger.md && git commit -m x",
        &at,
        &tree
    )
    .is_empty());
    let priced = format!("make append FILE=docs/records/review-ledger LINE=\"{OPEN}\" AGENT=a1 && git add dev && git commit -m row");
    assert!(run(&priced, &at, &tree).is_empty());
    let unpriced = format!("make append FILE=docs/records/review-ledger LINE=\"{OPEN}\" AGENT=bad && git add dev && git commit -m row");
    assert!(refused(&run(&unpriced, &at, &tree), "row short"));
    let unclosed = format!("make append FILE=docs/records/review-ledger LINE=\"{}\" AGENT=a1 && git add dev && git commit -m row", OPEN.trim_end_matches(" |"));
    assert!(run(&unclosed, &at, &tree).is_empty());
    let none = format!("make append FILE=docs/records/review-ledger LINE=\"{OPEN}\" AGENT=nobody && git add dev && git commit -m row");
    assert!(refused(&run(&none, &at, &tree), "row short"));
}

#[test]
fn a_pass_with_no_row_is_reported_never_refused() {
    let (_dir, at, tree) = world("owed");
    std::fs::write(
        tree.parent().unwrap().join("owed"),
        "ledger-owed: 1 check pass",
    )
    .unwrap();
    let got = run("git commit -m other", &at, &tree);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t.contains("ledger-owed")));
}

/// RED FIRST (477 T284): the owed report runs the gate binary there is and never builds one (`ask_gate_built`'s `L7R_GATE_STALE_OK`,
/// `L7R_GATE_NO_BUILD`) - a commit in a tree whose gate was stale rebuilt it inside the hook, 45.0 and 49.9 s (2026-12-09). The stale
/// binary also skips the launcher's source walk, as 451 T500's fresh one did.
#[test]
fn the_owed_report_never_builds_the_gate() {
    let (_dir, at, tree) = world("built");
    let launcher = tree.join("scripts/gates/l7r-gate.sh");
    std::fs::write(
        &launcher,
        "echo \"stale-ok=${L7R_GATE_STALE_OK:-} no-build=${L7R_GATE_NO_BUILD:-}\"\n",
    )
    .unwrap();
    let got = run("git commit -m other", &at, &tree);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t == "stale-ok=1 no-build=1"));
}

#[test]
fn the_repositorys_own_tools_come_first_and_nothing_else_is_read() {
    let (_dir, at, tree) = world("own");
    std::fs::create_dir_all(format!("{at}/scripts/gates")).unwrap();
    std::fs::write(format!("{at}/scripts/gates/l7r-gate.sh"), "echo own-owed\n").unwrap();
    let got = run("git commit -m x", &at, &tree);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t.contains("own-owed")));
    std::fs::write(
        format!("{at}/docs/records/review-ledger/2026-10.md"),
        [0xff_u8, 0xfe],
    )
    .unwrap();
    git(&at, &["add", "docs"]);
    let got = run("git commit -m rows", &at, &tree);
    assert!(refused(&got, "row short of a cell"));
    assert!(run("git status", &at, &tree).is_empty());
    assert!(run("echo 'then git commit -m x'", &at, &tree).is_empty());
    assert!(run("git commit -m x", "/", &tree).is_empty());
    std::fs::remove_dir_all(format!("{at}/docs/records/review-ledger")).unwrap();
    assert!(run("git commit -m x", &at, &tree).is_empty());
}

#[test]
fn the_escape_needs_a_reason_and_the_entry_runs() {
    let (_dir, at, tree) = world("esc");
    short(&at);
    git(&at, &["add", "docs"]);
    assert!(run(
        "LEDGER_LINT_OK=\"the row predates it\" git commit -m rows",
        &at,
        &tree
    )
    .is_empty());
    assert!(refused(
        &run("git commit -m rows  # LEDGER_LINT_OK", &at, &tree),
        "with no reason"
    ));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": "echo hi"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

/// 451 T295: git spelled by its path is git; a program whose name only ends in git is not.
#[test]
fn a_commit_is_read_however_git_is_spelled() {
    assert_eq!(
        commit_root("/usr/bin/git -C /x commit -m x").as_deref(),
        Some("/x")
    );
    assert_eq!(
        commit_root("command \\git commit -m x").as_deref(),
        Some(".")
    );
    assert_eq!(commit_root("/tmp/mygit commit -m x"), None);
}

/// 451 T446: a commit's reading of what it stages leaves the tree's index as it was where an entry is stale, so a commit of another
/// call's in the same tree does not meet the guard's lock.
#[test]
fn what_a_commit_stages_is_read_without_rewriting_the_index() {
    let (_d, at, tree) = world("stale");
    crate::shared::tool::stale(&Path::new(&at).join("other.md"));
    std::fs::write(
        format!("{at}/docs/records/review-ledger/2026-10.md"),
        format!("{HEAD}{GOOD}\n{GOOD}\n"),
    )
    .unwrap();
    let index = || std::fs::read(format!("{at}/.git/index")).unwrap();
    let before = index();
    let c = ctx(&at, &tree);
    assert!(stages_ledger(" git commit -a -m x ", &at, false, &c));
    assert!(stages_ledger(
        " git add -u && git commit -m x ",
        &at,
        false,
        &c
    ));
    assert!(index() == before, "the commit's reading rewrote the index");
}

/// 484 T04: the ledger is the folder's month files - the r0 data beside it is no ledger, and an appended short row is named as the
/// row appended, not by a line of a file it is not in yet.
#[test]
fn the_folders_month_files_are_the_ledger_and_its_neighbors_are_not() {
    let (_d, at, tree) = world("folder");
    std::fs::write(format!("{at}/docs/records/review-ledger-r0.json"), "[]\n").unwrap();
    let c = ctx(&at, &tree);
    assert!(!stages_ledger(
        " git add docs/records/review-ledger-r0.json && git commit -m r0 ",
        &at,
        false,
        &c
    ));
    let append = format!("make append FILE=docs/records/review-ledger LINE=\"{SHORT}\" && git add docs/records/review-ledger && git commit -m row");
    assert!(refused(
        &run(&append, &at, &tree),
        "the row appended: the cost cells"
    ));
}
