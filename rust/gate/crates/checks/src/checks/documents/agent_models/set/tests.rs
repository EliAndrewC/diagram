// One agent's row and file set together, each refusal with nothing written, and the list.

use karo_gate_core::ci::fixtures::{git, scratch};
use karo_os::tempdir::TempDir;

use super::super::rows::row;
use super::*;
use crate::checks::tests::put;

const FM: &str =
    "---\nname: a\nmodel: opus\neffort: high\nomitClaudeMd: true\n---\n\nmodel: said in the body\n";
const FILE_A: &str = ".claude/agents/a.md";

// A repository, itself its coordinator's tree, that holds agent `a` on Opus at high effort and `quiz` on the session's, all committed.
fn world(tag: &str) -> TempDir {
    let dir = scratch(tag);
    let rows: Rows = [
        ("a".to_owned(), row("opus", "high", "judges")),
        ("quiz".to_owned(), row(SESSION, SESSION, "writes a key")),
    ]
    .into();
    put(&dir, FILE, &rows::written(&rows));
    put(&dir, FILE_A, FM);
    put(
        &dir,
        ".claude/agents/quiz.md",
        "---\nname: quiz\n---\n\nbody\n",
    );
    put(
        &dir,
        ".claude/agents/new.md",
        "---\nname: new\n---\n\nbody\n",
    );
    put(&dir, ".claude/agents/bare.md", "body\n");
    git(&dir, &["init", "-q"]);
    commit(&dir);
    dir
}

fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    let who = ["-c", "user.name=a", "-c", "user.email=a@b"];
    git(dir, &[&who[..], &["commit", "-qm", "x"]].concat());
}

fn run(dir: &Path, words: &[&str]) -> Reply {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    cli(&words, dir, "2026-12-28")
}

fn text(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join(file)).unwrap()
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.set_by_command.
// Would catch a set that writes one of the two places, touches the file's body, or calls a new tier measured by the old one's trial.
#[test]
fn a_set_writes_the_row_and_the_file_together() {
    let dir = world("agent-set");
    let done = run(&dir, &["set", "a", "sonnet", "", "it reads", "", "S9"]);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert!(
        done.stdout
            .contains("sonnet high     it reads [to be read by S9]"),
        "{}",
        done.stdout
    );
    assert_eq!(
        text(&dir, FILE_A),
        FM.replacen("model: opus", "model: sonnet", 1)
    );
    let mut want = row("sonnet", "high", "it reads");
    want.place = "S9".to_owned();
    assert_eq!(rows::read(&dir).unwrap()["a"], want);
    commit(&dir);
    // the task that will read it named, then its trial recorded, the tier as it was
    let owed = run(&dir, &["set", "a", "", "", "it reads", NO, "S10"]);
    assert!(owed.stdout.contains("it reads [to be read by S10]"));
    commit(&dir);
    let read = run(&dir, &["set", "a", "", "", "it found all", TRIAL, "r.md"]);
    assert!(
        read.stdout
            .contains("it found all [trial 2026-12-28, r.md]"),
        "{}",
        read.stdout
    );
    commit(&dir);
    // two at once. Would catch the last agent alone written, or a refusal that holds for each of them said once an agent
    let done = run(&dir, &["set", "a new", "sonnet", "low", "it reads", "", ""]);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    let rows = rows::read(&dir).unwrap();
    for agent in ["a", "new"] {
        assert_eq!(rows[agent], row("sonnet", "low", "it reads"));
        let file = text(&dir, &format!(".claude/agents/{agent}.md"));
        assert!(file.contains("model: sonnet\neffort: low\n"), "{file}");
    }
    let shown = run(&dir, &["show", "a new"]).stdout;
    assert_eq!(shown.lines().count(), 2, "{shown}");
    commit(&dir);
    let said = run(&dir, &["set", "a new", "opus", "", "", "", ""]).stderr;
    assert_eq!(said, "agent-model: REFUSED - WHY=\"<why>\" is required\n");
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.set_by_command.
// Would catch a key left behind, which would stand over the session's, and a new agent that no command could give its row.
#[test]
fn the_keys_leave_the_file_for_the_session_s_and_are_added_where_there_were_none() {
    let dir = world("agent-set-session");
    let all = ["set", "a", SESSION, SESSION, "follows the session", "", ""];
    assert_eq!(run(&dir, &all).code, 0);
    assert_eq!(
        text(&dir, FILE_A),
        FM.replacen("model: opus\neffort: high\n", "", 1)
    );
    commit(&dir);
    let new = ["set", "new", "opus", "medium", "judges", "", ""];
    assert_eq!(run(&dir, &new).code, 0);
    assert_eq!(
        text(&dir, ".claude/agents/new.md"),
        "---\nname: new\nmodel: opus\neffort: medium\n---\n\nbody\n"
    );
    commit(&dir);
    let kept = ["set", "quiz", "", "", "read again", LIVE, "r.md"];
    assert_eq!(run(&dir, &kept).code, 0);
    assert_eq!(
        text(&dir, ".claude/agents/quiz.md"),
        "---\nname: quiz\n---\n\nbody\n"
    );
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.set_by_command.
#[test]
fn each_refusal_says_what_to_give_and_writes_nothing() {
    let dir = world("agent-set-refused");
    let before = (text(&dir, FILE), text(&dir, FILE_A));
    let cases: [(&[&str], &str); 12] = [
        (
            &["set", "a", "sonnet", "", "", "", ""],
            "WHY=\"<why>\" is required",
        ),
        (
            &["set", "a", "opus", "high", "again", "", ""],
            "read it, TRIED=no WHERE=<the task>",
        ),
        (
            &["set", "a", "sonnet", "", "judges", "", ""],
            "WHY= is the old row's reason",
        ),
        (
            &["set", "a", "fable", "", "better", "", ""],
            "(fable, high) is no tier",
        ),
        (
            &["set", "a", "sonnet", "", "passed", TRIAL, ""],
            "tried is trial, so when and where",
        ),
        (
            &["set", "none", "opus", "high", "judges", "", ""],
            "no agent \"none\"",
        ),
        (
            &["set", "bare", "opus", "high", "judges", "", ""],
            ".claude/agents/bare.md has no frontmatter",
        ),
        (
            &["set", BUILDER, "opus", "high", "builds", "", ""],
            "make tiers SET=builder-model=",
        ),
        // of several, one that cannot be set stops the rest
        (
            &["set", "a none", "sonnet", "", "it reads", "", ""],
            "no agent \"none\"",
        ),
        (
            &["set", " ", "opus", "high", "judges", "", ""],
            "A=\"<agent> ...\" is required",
        ),
        (&["show", "none"], "none: no row in"),
        (&["set", "a"], "show <agent>, or set <agent>"),
    ];
    for (words, want) in cases {
        let said = run(&dir, words);
        assert_eq!(said.code, 2, "{words:?}");
        assert!(said.stderr.contains(want), "{words:?}: {}", said.stderr);
    }
    assert_eq!((text(&dir, FILE), text(&dir, FILE_A)), before);
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.set_by_command.
// The recipe commits both files whole in the coordinator's tree. Would catch another's edit of the agent file going in with the set.
#[test]
fn a_file_someone_is_editing_is_refused_in_the_coordinator_s_tree() {
    let dir = world("agent-set-edited");
    put(&dir, FILE_A, &format!("{FM}a draft\n"));
    let said = run(&dir, &["set", "a", "sonnet", "", "it reads", "", ""]);
    assert!(
        said.stderr
            .contains(".claude/agents/a.md holds an uncommitted edit"),
        "{}",
        said.stderr
    );
    // a builder's tree is no such tree: what it holds goes in with its hand-in
    let tree = scratch("agent-set-pool");
    let at = tree.join("t");
    git(
        &dir,
        &["worktree", "add", "-q", "--detach", at.to_str().unwrap()],
    );
    put(&at, FILE_A, &format!("{FM}a draft\n"));
    let said = run(&at, &["set", "a", "sonnet", "", "it reads", "", ""]);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.unmeasured_listed.
#[test]
fn the_list_puts_those_not_measured_first_and_the_builders_settings_last() {
    let dir = world("agent-list");
    run(&dir, &["set", "a", "", "", "found all", TRIAL, "r.md"]);
    let said = run(&dir, &[]).stdout;
    let at = |word: &str| said.find(word).unwrap();
    assert!(at("not yet measured, 1:") < at("  quiz "), "{said}");
    assert!(at("  quiz ") < at("tried on recorded cases, 1:"), "{said}");
    assert!(at("tried on recorded cases, 1:") < at("  a "), "{said}");
    assert!(at("  a ") < at("  builder-model "), "{said}");
    assert_eq!(run(&dir, &["show", ""]).stdout, said);
    assert_eq!(
        run(&dir, &["show", "a"]).stdout,
        "  a                      opus high       found all [trial 2026-12-28, r.md]\n"
    );
    // outside a repository, and with no list of settings, the rows are still listed
    let plain = scratch("agent-list-plain");
    put(&plain, FILE, "{}\n");
    let said = run(&plain, &[]).stdout;
    let unread = said.contains("builder-effort         UNREADABLE - ");
    assert!(unread, "{said}");
}
