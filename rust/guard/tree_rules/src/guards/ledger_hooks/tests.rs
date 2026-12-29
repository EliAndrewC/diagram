// The decider over a tree on disk whose git repository is held in memory: the lint and the cost run in process
// (`karo_records::ledger`), the gate's `reviews ledger-owed` stood in for by a file's words. `tests/hooks/test-ledger-hooks.sh` drives the
// hook itself.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{commit_root, decide, judge, stages_ledger, Ctx};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::{launcher, says};

mod e2e;

const HEAD: &str = "## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";
const GOOD: &str = "| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - | 412 s | 3100k in (2900k cached) / 4.2k out |";
const SHORT: &str =
    "| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - | ~7 min | lots |";
// A whole row short of its cost cells, which `AGENT=` closes.
const OPEN: &str = "| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - |";

// The repository is held in memory: no process is started, and the guard's own questions are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

// A repository with a whole ledger, a tree whose gate wrapper prints a file's words as the owed report, and a projects directory where
// agent `a1` has a transcript.
fn world(tag: &str) -> (karo_os::tempdir::TempDir, String, PathBuf) {
    world_by(tag, git)
}

// [`world`], its repository made by `git`: the one held in memory, or `e2e.rs`'s real one.
fn world_by(tag: &str, git: fn(&str, &[&str])) -> (karo_os::tempdir::TempDir, String, PathBuf) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-ledger-{tag}"));
    let repo = d.join("repo");
    let gates = d.join("tree/scripts/gates");
    let subagents = d.join("projects/p/s/subagents");
    for dir in [
        &repo.join("dev"),
        &repo.join(".tooling/logs/review-ledger"),
        &gates,
        &subagents,
    ] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let at = repo.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    std::fs::write(
        repo.join(".tooling/logs/review-ledger/2026-10.md"),
        format!("{HEAD}{GOOD}\n"),
    )
    .unwrap();
    std::fs::write(repo.join("other.md"), "x\n").unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    let owed = d.join("owed");
    launcher(&gates.join("karo-gate.sh"), move |_| {
        std::fs::read_to_string(&owed).map_or_else(|_| says(1, ""), |t| says(0, &t))
    });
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
        wait: Duration::from_secs(60),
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
        format!("{at}/.tooling/logs/review-ledger/2026-10.md"),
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
    assert_eq!(
        commit_root("git --config-env a.b=HOME -C /x commit").as_deref(),
        Some("/x")
    );
    assert_eq!(commit_root("git status && git -C"), None);
    assert_eq!(commit_root("git -c"), None);
    assert_eq!(commit_root("echo 'git commit"), None);
    assert_eq!(commit_root("grep -n 'git commit' f"), None);
}

#[test]
fn a_staged_short_row_is_refused_and_named() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
    let (_dir, at, tree) = world("short");
    short(&at);
    git(&at, &["add", ".tooling/logs/review-ledger/2026-10.md"]);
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
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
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
            "git add .tooling/logs/review-ledger && git commit -m rows",
            &at,
            &tree
        ),
        "row short"
    ));
    assert!(refused(
        &run("git add .tooling/ && git commit -m rows", &at, &tree),
        "row short"
    ));
    assert!(run("git add other.md && git commit -m other", &at, &tree).is_empty());
}

#[test]
fn a_row_the_command_appends_is_judged_with_the_ledger() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
    let (_dir, at, tree) = world("append");
    // by each name `make append` takes for the ledger, the two from before the logs moved among them
    for name in [
        ".tooling/logs/review-ledger",
        ".tooling/logs/review-ledger.md",
        "docs/records/review-ledger",
        "docs/records/review-ledger.md",
    ] {
        let append =
            format!("make append FILE={name} LINE=\"{SHORT}\" && git add dev && git commit -m row");
        assert!(refused(&run(&append, &at, &tree), "row short"), "{name}");
    }
    assert!(run(
        &format!("make append FILE=.tooling/logs/review-ledger/ LINE=\"{GOOD}\" && git add dev && git commit -m row"),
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
    let priced = format!("make append FILE=.tooling/logs/review-ledger LINE=\"{OPEN}\" AGENT=a1 && git add dev && git commit -m row");
    assert!(run(&priced, &at, &tree).is_empty());
    let unpriced = format!("make append FILE=.tooling/logs/review-ledger LINE=\"{OPEN}\" AGENT=bad && git add dev && git commit -m row");
    assert!(refused(&run(&unpriced, &at, &tree), "row short"));
    let unclosed = format!("make append FILE=.tooling/logs/review-ledger LINE=\"{}\" AGENT=a1 && git add dev && git commit -m row", OPEN.trim_end_matches(" |"));
    assert!(run(&unclosed, &at, &tree).is_empty());
    let none = format!("make append FILE=.tooling/logs/review-ledger LINE=\"{OPEN}\" AGENT=nobody && git add dev && git commit -m row");
    assert!(refused(&run(&none, &at, &tree), "row short"));
}

#[test]
fn a_pass_with_no_row_is_reported_never_refused() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.commit_told.
    let (_dir, at, tree) = world("owed");
    std::fs::write(
        tree.parent().unwrap().join("owed"),
        "ledger-owed: 1 check pass",
    )
    .unwrap();
    let got = run("git commit -m other", &at, &tree);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t.contains("ledger-owed")));
}

// Catches the notice repeated at each commit: a session is told once while the words stand, again when they change, and an agent under
// the same session id is told for itself. A commit that is refused has told nothing.
#[test]
fn an_unchanged_owed_report_is_said_once_a_session() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.notice_once_unchanged.
    let (_dir, at, tree) = world("once");
    let owed = tree.parent().unwrap().join("owed");
    let commit = |agent: &str, passes: bool| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"session_id": "s1", "agent_id": agent, "tool_input": {"command": "git commit -m x"}}),
        };
        let got = judge(&e, &Session::from_input(&e.input), &ctx(&at, &tree));
        for a in &got {
            if let (Answer::OnPass(p), true) = (a, passes) {
                (p.apply)(&p.with);
            }
        }
        !got.is_empty()
    };
    std::fs::write(&owed, "ledger-owed: 1 check pass").unwrap();
    assert!(commit("", false));
    assert!(commit("", true));
    assert!(!commit("", true));
    assert!(commit("a1", true));
    assert!(!commit("a1", true));
    std::fs::write(&owed, "ledger-owed: 2 check passes").unwrap();
    assert!(commit("", true));
}

// The owed report runs the gate binary there is and never builds one (`ask_gate_apart`'s `KARO_GATE_STALE_OK`, `KARO_GATE_NO_BUILD`): a
// stale gate rebuilt inside the hook would hold the commit for most of a minute.
#[test]
fn the_owed_report_never_builds_the_gate() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.commit_told.
    let (_dir, at, tree) = world("built");
    // run, not stood in for: its environment is what is asserted
    let tree = tree.join("run");
    let launcher = tree.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    std::fs::write(
        &launcher,
        "echo \"stale-ok=${KARO_GATE_STALE_OK:-} no-build=${KARO_GATE_NO_BUILD:-}\"\n",
    )
    .unwrap();
    let got = run("git commit -m other", &at, &tree);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t == "stale-ok=1 no-build=1"));
}

// A listing that is slow is not waited for: its commit is told nothing, no second listing starts while it runs, and a later commit is
// told its words. Past the hour they are asked for again, and a listing that ends in time leaves nothing kept.
#[test]
fn a_slow_owed_report_is_told_by_a_later_commit() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.slow_listing_told_late.
    let (_dir, at, tree) = world("slow");
    let gates = format!("{at}/scripts/gates");
    let write = |body: &str| std::fs::write(format!("{gates}/karo-gate.sh"), body).unwrap();
    std::fs::create_dir_all(&gates).unwrap();
    write("echo run >> runs\nuntil [ -e go ]; do sleep 0.02; done\necho slow-owed\n");
    let kept = Path::new(&at).join(".git").join(super::KEPT);
    let commit = |wait| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_input": {"command": "git commit -m x"}}),
        };
        let c = Ctx {
            wait,
            ..ctx(&at, &tree)
        };
        judge(&e, &Session::from_input(&e.input), &c)
    };
    assert!(commit(Duration::ZERO).is_empty());
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), "");
    assert!(commit(Duration::ZERO).is_empty());
    std::fs::write(format!("{at}/go"), "").unwrap();
    let start = std::time::Instant::now();
    while std::fs::read_to_string(&kept).unwrap().is_empty()
        && start.elapsed() < Duration::from_secs(60)
    {
        std::thread::sleep(Duration::from_millis(20));
    }
    let got = commit(Duration::ZERO);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t == "slow-owed"));
    assert_eq!(
        std::fs::read_to_string(format!("{at}/runs")).unwrap(),
        "run\n"
    );
    write("echo fast-owed\n");
    let old = SystemTime::now() - super::KEPT_FOR;
    let file = std::fs::File::options().write(true).open(&kept).unwrap();
    file.set_modified(old).unwrap();
    let got = commit(Duration::from_secs(60));
    assert!(matches!(&got[..], [Answer::Notice(t)] if t == "fast-owed"));
    assert!(!kept.exists());
}

#[test]
fn the_repositorys_own_tools_come_first_and_nothing_else_is_read() {
    let (_dir, at, tree) = world("own");
    std::fs::create_dir_all(format!("{at}/scripts/gates")).unwrap();
    std::fs::write(
        format!("{at}/scripts/gates/karo-gate.sh"),
        "echo own-owed\n",
    )
    .unwrap();
    let got = run("git commit -m x", &at, &tree);
    assert!(matches!(&got[..], [Answer::Notice(t)] if t.contains("own-owed")));
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // where neither the repository nor the guard's tree has one, the running build's, told the repository
    let kept = tree.parent().unwrap().join("kept");
    karo_os::testkit::tools_elsewhere(Path::new(&at), &kept);
    std::fs::write(
        kept.join("scripts/gates/karo-gate.sh"),
        "echo \"owed of $KARO_PROJECT_TREE\"\n",
    )
    .unwrap();
    let got = run("git commit -m x", &at, &tree.join("none"));
    assert!(matches!(&got[..], [Answer::Notice(t)] if *t == format!("owed of {at}")));
    std::fs::write(
        format!("{at}/.tooling/logs/review-ledger/2026-10.md"),
        [0xff_u8, 0xfe],
    )
    .unwrap();
    git(&at, &["add", ".tooling"]);
    let got = run("git commit -m rows", &at, &tree);
    assert!(refused(&got, "could not be read"));
    assert!(run("git status", &at, &tree).is_empty());
    assert!(run("echo 'then git commit -m x'", &at, &tree).is_empty());
    assert!(run("git commit -m x", "/", &tree).is_empty());
    std::fs::remove_dir_all(format!("{at}/.tooling/logs/review-ledger")).unwrap();
    assert!(run("git commit -m x", &at, &tree).is_empty());
}

#[test]
fn the_escape_needs_a_reason_and_the_entry_runs() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
    let (_dir, at, tree) = world("esc");
    short(&at);
    git(&at, &["add", ".tooling"]);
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

// Git spelled by its path is git; a program whose name only ends in git is not.
#[test]
fn a_commit_is_read_however_git_is_spelled() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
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

// The ledger is the folder's month files - the r0 data beside it is no ledger, and an appended short row is named as the
// row appended, not by a line of a file it is not in yet.
#[test]
fn the_folders_month_files_are_the_ledger_and_its_neighbors_are_not() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
    let (_d, at, tree) = world("folder");
    std::fs::write(format!("{at}/.tooling/logs/review-ledger-r0.json"), "[]\n").unwrap();
    let c = ctx(&at, &tree);
    assert!(!stages_ledger(
        " git add .tooling/logs/review-ledger-r0.json && git commit -m r0 ",
        &at,
        false,
        &c
    ));
    let append = format!("make append FILE=.tooling/logs/review-ledger LINE=\"{SHORT}\" && git add .tooling/logs/review-ledger && git commit -m row");
    assert!(refused(
        &run(&append, &at, &tree),
        "the row appended: the cost cells"
    ));
}

// Catches an unreadable ledger refused as a short row over an empty list, its reader sent to look for a row no one named (S1676).
#[test]
fn a_ledger_that_cannot_be_read_is_refused_as_that() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
    let (_dir, at, tree) = world("unread");
    let file = ".tooling/logs/review-ledger/2026-10.md";
    std::fs::write(format!("{at}/{file}"), b"| caf\xe9 |\n").unwrap();
    git(&at, &["add", file]);
    let got = run("git commit -m rows", &at, &tree);
    assert!(refused(&got, "could not be read"));
    assert!(refused(&got, &format!("  {file}: ")) && refused(&got, "UTF-8"));
    assert!(refused(&got, "LEDGER_LINT_OK=") && !refused(&got, "short of a cell"));
}
