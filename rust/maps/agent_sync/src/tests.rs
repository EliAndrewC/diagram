// The text every dispatch of a check shares stands in its agent file, in step with its source; and what the command answers where a
// file cannot be read or written.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::git;
use karo_gate_review_worlds::{dir, put};

use super::{cli, promoted, render, stale, write, Promoted, SyncTable, HEAD, RULE, SYNC};

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn sources(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    pairs.iter().map(|(s, t)| (*s, (*t).to_owned())).collect()
}

const STALE: &str = "an agent file's generated guidelines differ from their source - run `make agent-sync` and commit the agent file";

// The real tree's agent files.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file.
#[test]
fn every_agent_file_carries_its_sources_as_they_are() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let bad = stale(&root, SYNC).unwrap();
    assert!(bad.is_empty(), "{STALE}: {bad:?}");
    // would catch: this rule's file moved, the promotion runner then writing copies by a rule the snapshot replaces
    assert!(root.join(RULE).is_file());
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file.
#[test]
fn render_replaces_the_generated_part_and_keeps_the_agents_own_text() {
    let own = "---\nname: x\n---\nThe agent's own contract.";
    let once = render(
        own,
        &sources(&[("dev/a.md", "rule one\n"), ("dev/b.md", "rule two\n")]),
    );
    assert!(once.starts_with(own));
    assert!(once.contains("<!-- generated: dev/a.md -->\nrule one\n<!-- /generated: dev/a.md -->"));
    let revised = sources(&[
        ("dev/a.md", "rule one, revised\n"),
        ("dev/b.md", "rule two\n"),
    ]);
    let again = render(&once, &revised);
    assert_eq!(again.matches(HEAD).count(), 1);
    assert!(again.contains("rule one, revised"));
    let after = again
        .split(HEAD)
        .nth(1)
        .unwrap()
        .replace("rule one, revised", "");
    assert!(!after.contains("rule one\n"));
    assert_eq!(render(&again, &revised), again, "idempotent");
    // a section left inside the agent's own part (before the heading) is taken out
    let stray = render(
        "own\n<!-- generated: dev/a.md -->\nold\n<!-- /generated: dev/a.md -->\nmore",
        &sources(&[("dev/a.md", "new")]),
    );
    assert_eq!(
        stray,
        format!("own\nmore\n\n{HEAD}\n\n<!-- generated: dev/a.md -->\nnew\n<!-- /generated: dev/a.md -->\n")
    );
}

// A scratch clone holding one agent file `c.md` that carries `dev/g.md`.
fn scratch(name: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = dir(name);
    put(&d, "dev/g.md", "the rule\n");
    put(&d, ".claude/agents/c.md", "contract\n");
    d
}

const ONE: SyncTable<'static> = &[(".claude/agents/c.md", &["dev/g.md"])];

// Asserts AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file.
#[test]
fn check_and_write_name_what_moved() {
    let d = scratch("agent-sync-cycle");
    let got = cli(&args(&["--check"]), &d, ONE);
    assert_eq!(got.code, 1);
    assert!(got.stdout.contains("run `make agent-sync`"));
    assert_eq!(
        got.stdout,
        "agent-sync: .claude/agents/c.md differs from dev/g.md - run `make agent-sync` and commit the agent file\n"
    );
    let got = cli(&[], &d, ONE);
    assert_eq!(got.code, 0);
    assert!(got.stdout.contains("1 agent file(s) written"));
    assert_eq!(
        got.stdout,
        "agent-sync: 1 agent file(s) written: .claude/agents/c.md\n"
    );
    let got = cli(&args(&["--check"]), &d, ONE);
    assert_eq!((got.code, got.stdout.as_str()), (0, ""));
    let text = std::fs::read_to_string(d.join(".claude/agents/c.md")).unwrap();
    assert!(text.contains("the rule"));
    let got = cli(&[], &d, ONE);
    assert_eq!(got.code, 0);
    assert!(got.stdout.contains("all in step"));
}

// A `\r\n` file is read with `\n`, so one in step is left as it is; one out of step is written with `\n`.
#[test]
fn a_crlf_file_is_read_as_python_text_mode_reads_it() {
    let d = scratch("agent-sync-crlf");
    assert_eq!(write(&d, ONE).unwrap(), [".claude/agents/c.md"]);
    let synced = std::fs::read_to_string(d.join(".claude/agents/c.md")).unwrap();
    std::fs::write(d.join(".claude/agents/c.md"), synced.replace('\n', "\r\n")).unwrap();
    assert_eq!(stale(&d, ONE).unwrap(), []);
    put(&d, "dev/g.md", "the rule\r\nrevised\r");
    assert_eq!(write(&d, ONE).unwrap(), [".claude/agents/c.md"]);
    let now = std::fs::read_to_string(d.join(".claude/agents/c.md")).unwrap();
    assert!(!now.contains('\r') && now.contains("the rule\nrevised\n<!-- /generated"));
}

// A missing or undecodable file, or an agent file that cannot be written: exit 1, nothing on stdout, a `Traceback` line.
#[test]
fn a_file_unread_or_unwritten_is_the_pythons_raise() {
    let raised = |root: &Path, words: &[&str], sync: SyncTable<'_>| {
        let got = cli(&args(words), root, sync);
        (
            got.code,
            got.stdout.is_empty(),
            got.stderr.starts_with(
                "Traceback (most recent call last):\n  karo-gate reviews agent-sync\n",
            ),
        )
    };
    let d = scratch("agent-sync-raise");
    let no_source: SyncTable<'static> = &[(".claude/agents/c.md", &["dev/none.md"])];
    let no_agent: SyncTable<'static> = &[(".claude/agents/none.md", &["dev/g.md"])];
    for words in [&[][..], &["--check"][..]] {
        assert_eq!(raised(&d, words, no_source), (1, true, true));
        assert_eq!(raised(&d, words, no_agent), (1, true, true));
    }
    std::fs::write(d.join("dev/g.md"), [0xff_u8]).unwrap();
    assert_eq!(raised(&d, &[], ONE), (1, true, true));
    // the first agent file is written before the second, read-only, refuses: it stays written
    put(&d, "dev/g.md", "the rule\n");
    put(&d, ".claude/agents/d.md", "read only\n");
    let ro = d.join(".claude/agents/d.md");
    let mut perms = std::fs::metadata(&ro).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&ro, perms).unwrap();
    let two: SyncTable<'static> = &[
        (".claude/agents/c.md", &["dev/g.md"]),
        (".claude/agents/d.md", &["dev/g.md"]),
    ];
    assert_eq!(raised(&d, &[], two), (1, true, true));
    let first = std::fs::read_to_string(d.join(".claude/agents/c.md")).unwrap();
    assert!(first.contains(HEAD));
}

#[test]
fn a_bad_command_line_is_argparses_exit_two() {
    let got = cli(&args(&["extra"]), Path::new("."), ONE);
    assert_eq!((got.code, got.stdout.as_str()), (2, ""));
    assert!(got.stderr.contains("usage: karo-gate reviews agent-sync"));
}

// Would catch: copies written by a rule the snapshot replaces or `develop` does not hold, a page taken away read as an empty one, and an
// answer that names a copy in step.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_promotion_s_copies_are_answered_only_where_this_build_s_rule_is_the_one_in_force() {
    let d = scratch("agent-sync-promoted");
    git(&d, &["init", "-q", "-b", "main"]);
    git(&d, &["config", "user.email", "t@t"]);
    git(&d, &["config", "user.name", "t"]);
    let commit = || {
        git(&d, &["add", "-A"]);
        git(&d, &["commit", "-qm", "c"]);
        git(&d, &["rev-parse", "HEAD"])
    };
    let none = Promoted::default();
    let out_of_step = commit();
    write(&d, ONE).unwrap();
    let base = commit();
    put(&d, "other.txt", "x\n");
    assert_eq!(promoted(&d, &base, &commit(), ONE), none);
    put(&d, "dev/g.md", "the rule, revised\n");
    let page = commit();
    let got = promoted(&d, &base, &page, ONE);
    assert_eq!(got.changed, ["dev/g.md"]);
    write(&d, ONE).unwrap();
    let text = std::fs::read_to_string(d.join(".claude/agents/c.md")).unwrap();
    assert_eq!(got.files, [(".claude/agents/c.md".to_owned(), text)]);
    // the page and its copy changed together, nothing is stale
    let both = commit();
    assert_eq!(promoted(&d, &base, &both, ONE), none);
    // `develop`'s own copies are not as this build writes them
    assert_eq!(promoted(&d, &out_of_step, &page, ONE), none);
    put(&d, "dev/g.md", "the rule again\n");
    put(&d, RULE, "// another rule\n");
    assert_eq!(promoted(&d, &both, &commit(), ONE), none);
    std::fs::remove_file(d.join("dev/g.md")).unwrap();
    let ruled = git(&d, &["rev-parse", "HEAD"]);
    assert_eq!(promoted(&d, &ruled, &commit(), ONE), none);
    std::fs::remove_file(d.join(".claude/agents/c.md")).unwrap();
    assert_eq!(promoted(&d, &both, &commit(), ONE), none);
}
