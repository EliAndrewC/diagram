// The decider over a real tree (`tests/hooks/test-conflict-marker-hooks.sh`, replayed through the shim, is the verdict).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use super::{
    assignments, conflicted, decide, declares_exemption, expand, has_conflict, judge, pathspecs,
    staged_by,
};
use crate::protocol::{Answer, Event};
use l7r_base::session::Session;
use l7r_base::tool::ask;

fn triple() -> String {
    format!(
        "{} HEAD\nmine\n{}\ntheirs\n{} other\n",
        "<".repeat(7),
        "=".repeat(7),
        ">".repeat(7)
    )
}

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

// A repository with a tracked file, committed clean.
fn repo(tag: &str) -> l7r_base::tempdir::Held<String> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-conflict-{tag}"));
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join("a.md"), "base\n").unwrap();
    std::fs::write(d.join("sub/ok.md"), "clean\n").unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    let held = at;
    d.hold(held)
}

fn run(cmd: &str, at: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}}),
    };
    judge(&e, &Session::from_input(&e.input), at)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// States `CONFLICT_MARKERS_NEVER_STAGED.conflict_refused`.
#[test]
fn only_the_triple_in_order_at_column_zero_is_a_conflict() {
    let t = triple();
    let (open, mid, close) = ("<".repeat(7), "=".repeat(7), ">".repeat(7));
    assert!(has_conflict(&t) && has_conflict(&format!("doc\n\n```\n{t}```\n")));
    assert!(
        !has_conflict(&format!("A heading\n{mid}\n\ntext\n"))
            && !has_conflict(&format!("{open} is what git writes\n"))
    );
    let indented = t
        .lines()
        .map(|l| format!("    {l}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!has_conflict(&indented) && !has_conflict(&format!("{close} x\n{mid}\n{open} y\n")));
}

// States `CONFLICT_MARKERS_NEVER_STAGED.file_declares`.
#[test]
fn a_file_exempts_itself_only_with_a_real_declaration_near_its_top() {
    let t = triple();
    assert!(!has_conflict(&format!(
        "CONFLICT_MARKERS_OK: this doc must show one\n{t}"
    )));
    assert!(!has_conflict(&format!(
        "# CONFLICT_MARKERS_OK: a fixture that must hold one\n{t}"
    )));
    assert!(has_conflict(&format!("CONFLICT_MARKERS_OK: x\n{t}")));
    assert!(has_conflict(&format!(
        "a doc saying to put `CONFLICT_MARKERS_OK: <reason>` here\n{t}"
    )));
    assert!(has_conflict(&format!(
        "CONFLICT_MARKERS_OK: <reason> goes here\n{t}"
    )));
    assert!(has_conflict(&format!(
        "{}CONFLICT_MARKERS_OK: too far down to count\n{t}",
        "\n".repeat(40)
    )));
    assert!(!declares_exemption("nothing here"));
}

// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn a_commands_assignments_expand_into_its_paths() {
    let vars = assignments("CL=/x; D=\"/y\" git add ; CL=/z");
    assert_eq!(
        vars,
        [
            ("CL".to_owned(), "/z".to_owned()),
            ("D".to_owned(), "/y".to_owned())
        ]
    );
    assert_eq!(expand("$CL/a ${D}/b $E", &vars), "/z/a /y/b $E");
}

// States `CONFLICT_MARKERS_NEVER_STAGED.conflict_refused`.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn git_is_asked_what_would_be_staged() {
    let at = repo("add");
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(refused(&run("git add -A", &at), "a.md"));
    assert!(refused(
        &run(&format!("CL={at}; git -C $CL add -A"), "/"),
        "still carries a merge conflict"
    ));
    assert!(refused(&run("cd sub; git -C .. add -A", &at), "a.md"));
    // git by its path or behind a `\\` is git; a name only ending in git is not (451 T295)
    assert!(refused(&run("/usr/bin/git add -A", &at), "a.md"));
    assert!(refused(&run("command \\git add -A", &at), "a.md"));
    assert!(run("/tmp/mygit add -A", &at).is_empty());
    assert!(run("git add sub/ok.md", &at).is_empty());
    assert!(run("cd sub && git add .", &at).is_empty());
    git(&at, &["add", "a.md"]);
    std::fs::write(format!("{at}/b.md"), triple()).unwrap();
    git(&at, &["add", "b.md"]);
    let got = run("git commit -m \"a.md named here\" && echo done", &at);
    assert!(refused(&got, "a.md") && refused(&got, "b.md"));
}

// States `CONFLICT_MARKERS_NEVER_STAGED.conflict_refused`.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn a_commit_is_judged_by_what_it_carries() {
    let at = repo("commit");
    assert!(run("git commit -m clean", &at).is_empty());
    assert!(staged_by("git commit -m 'a.md' --author 'x'", &at).is_empty());
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(run("git commit -m x", &at).is_empty());
    assert!(refused(&run("git commit -am wip", &at), "a.md"));
    assert!(refused(&run("git commit --all -m wip", &at), "a.md"));
    assert!(refused(&run("git commit -m wip -- a.md", &at), "a.md"));
    assert!(run("git commit -m wip -- sub/ok.md", &at).is_empty());
}

// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn only_a_real_add_or_commit_is_read() {
    let at = repo("shapes");
    assert!(staged_by("git -C /somewhere", &at).is_empty());
    assert!(run("echo add; git add sub/ok.md", &at).is_empty());
    std::fs::remove_file(format!("{at}/sub/ok.md")).unwrap();
    assert!(run("git add -A", &at).is_empty());
    for cmd in [
        "",
        "ls",
        "echo git add",
        "git -C",
        "git status add",
        "echo 'git add",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
    assert!(staged_by("git -c a=b add missing.md", &at).is_empty());
    assert!(staged_by("git -C /no/such/repo add -A", &at).is_empty());
    assert!(conflicted(
        &["/no/such/file".to_owned(), at.clone()]
            .into_iter()
            .collect()
    )
    .is_empty());
}

// States `CONFLICT_MARKERS_NEVER_STAGED.conflict_refused`.
#[test]
fn the_escape_needs_a_reason_and_the_entry_reads_the_cwd() {
    let at = repo("esc");
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(run(
        "git add -A  # CONFLICT_MARKERS_OK: a fixture holding one",
        &at
    )
    .is_empty());
    assert!(refused(
        &run("git add -A  # CONFLICT_MARKERS_OK", &at),
        "with no reason"
    ));
    let one = run("git add a.md", &at);
    assert!(refused(&one, "BLOCKED: this would stage"));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": "echo hi"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// 451 T446: what an add or a commit stages is read on a private index - with another's `index.lock` standing, the dry run no longer
// dies and leaves a conflicted file unseen, and with a stale entry the tree's index is left as it was.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn what_is_staged_is_read_with_the_index_locked_and_leaves_it_as_it_was() {
    let r = repo("locked");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    l7r_base::tool::stale(&Path::new(at).join("sub/ok.md"));
    let index = || std::fs::read(format!("{at}/.git/index")).unwrap();
    let before = index();
    let want = BTreeSet::from([format!("{at}/a.md")]);
    std::fs::write(format!("{at}/.git/index.lock"), "").unwrap();
    assert_eq!(staged_by("git add .", at), want);
    std::fs::remove_file(format!("{at}/.git/index.lock")).unwrap();
    assert_eq!(staged_by("git commit -a -m x", at), want);
    assert!(index() == before, "the staged read rewrote the index");
}

// 477 T578: a hand resolution that deleted the closer but left its opener and the middle (1ca33c1dc9's plan.md, two `HEAD` openers
// and one middle) is still a conflict, as is an opener and a closer with the middle gone; a lone marker stays prose.
// States `CONFLICT_MARKERS_NEVER_STAGED.conflict_refused`.
#[test]
fn a_half_removed_conflict_is_still_one() {
    let (open, mid, close) = ("<".repeat(7), "=".repeat(7), ">".repeat(7));
    assert!(has_conflict(&format!(
        "parts\n\n{open} HEAD\n### T575\n{mid}\n### T576\n\nbody\n\n{open} HEAD\n### T572\n"
    )));
    assert!(has_conflict(&format!("{open} HEAD\nmine\n{close} other\n")));
    assert!(has_conflict(&format!("{mid}\ntheirs\n{close} other\n")));
    assert!(!has_conflict(&format!("{open} HEAD\nmine\n")));
    assert!(!has_conflict(&format!("{close} x\n{mid}\n{open} y\n")));
}

// 477 T578: a commit is judged by what its index holds - a conflict staged and then mended in the work tree alone still refuses,
// and a merge's `git commit --no-edit` over a half-resolved file staged by hand is refused.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn a_commit_reads_the_index() {
    let r = repo("index");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    assert!(refused(&run("git commit -m x", at), "a.md"));
    assert!(refused(&run("git commit --no-edit", at), "a.md"));
    // -a and a named path take the mended work-tree copy, not the staged one
    assert!(run("git commit -am x", at).is_empty());
    assert!(run("git commit -m x -- a.md", at).is_empty());
    git(at, &["add", "a.md"]);
    assert!(run("git commit -m x", at).is_empty());
    // a conflict in the work tree alone, committed by -a, is still refused
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(refused(&run("git commit -am x", at), "a.md"));
}

// States `CONFLICT_MARKERS_NEVER_STAGED.conflict_refused`.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn a_merges_commit_over_a_half_resolved_file_is_refused() {
    let r = repo("merge");
    let at = r.as_str();
    git(at, &["checkout", "-q", "-b", "side"]);
    std::fs::write(format!("{at}/a.md"), "theirs\n").unwrap();
    git(at, &["commit", "-q", "-am", "side"]);
    git(at, &["checkout", "-q", "main"]);
    std::fs::write(format!("{at}/a.md"), "mine\n").unwrap();
    git(at, &["commit", "-q", "-am", "main"]);
    let all = [
        "-C",
        at,
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "merge",
        "-q",
        "side",
    ];
    assert!(!ask(Path::new("/"), "git", &all, "").ok());
    let text = std::fs::read_to_string(format!("{at}/a.md")).unwrap();
    let half: String = text
        .lines()
        .filter(|l| !l.starts_with(&">".repeat(7)))
        .flat_map(|l| [l, "\n"])
        .collect();
    std::fs::write(format!("{at}/a.md"), half).unwrap();
    git(at, &["add", "a.md"]);
    assert!(refused(&run("git commit --no-edit", at), "a.md"));
}

// 477 T578 r549: a short flag cluster ending in `m` or `F` takes the next word as its message or file, not a path - `-am x` named
// `x` as a pathspec, so the commit's index went unread.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn a_clusters_message_is_not_a_path() {
    let words = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    assert!(pathspecs(&words("-am x")).is_empty());
    assert!(pathspecs(&words("-aF msg.txt")).is_empty());
    assert!(pathspecs(&words("--message x -a")).is_empty());
    assert_eq!(pathspecs(&words("-m x -- a.md")), ["a.md"]);
    assert_eq!(pathspecs(&words("-a a.md")), ["a.md"]);
}

// 490 T94: the spellings that staged a conflict unseen - a later line, `git stage`, an option before the verb, a subshell, a string
// a shell runs - and an add from a subdirectory, whose paths git names from the repository's top.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn every_spelling_of_an_add_is_read() {
    let r = repo("spelled");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let passed: Vec<&str> = [
        "git status\ngit add -A",
        "git status &\ngit add -A",
        "git stage -A",
        "git --no-pager add -A",
        "git --git-dir .git add -A",
        "git -C sub -C .. add -A",
        "(git add -A)",
        "(cd sub && ls); git add .",
        "{ git add -A; }",
        "echo $(git add -A)",
        "if true; then git add -A; fi",
        "bash -c 'git add -A'",
        "bash -c 'cd sub; ls'; git add .",
        "bash --norc -euo pipefail -c \"cd sub\ngit -C .. add -A\"",
        "bash --rcfile x -c 'git add -A'",
        "env X=1 /bin/sh -lc 'git status; git add -A'",
        "eval 'git add -A'",
        "eval cd sub; git add ..",
        "bash <<'E'\ngit add -A\nE",
        "bash -s <<E\ncd sub\ngit add ..\nE",
        "bash -s x <<E\ngit add -A\nE",
        "cat <<'E' | bash\ngit add -A\nE",
        "bash run.sh git add -A",
        "# don't stop\ngit add -A\n# that's all",
        "git add -A # don't",
        "git add -A > /tmp/log 2>&1",
        "cd sub && git add -A",
        "cd sub && git add ../a.md",
        "cd sub && git commit -am wip",
        "git commit -m \"#1\" -a",
        "git commit -m \"it's\" -a",
    ]
    .into_iter()
    .filter(|cmd| !refused(&run(cmd, at), "a.md"))
    .collect();
    assert!(passed.is_empty(), "{passed:#?}");
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    // a redirect is no path the commit names, so its staged copies are read
    let heredoc = "cd sub && git commit -F - <<'E' > /tmp/log\nmsg\nE";
    assert!(refused(&run(heredoc, at), "a.md"));
}

// 490 T94: what stages nothing of the conflict still passes - a heredoc's text no shell runs, a quoted command, a clean path by
// each new spelling, a `cd` kept after a line's end - and strings nested past the reader's depth end it.
// States `CONFLICT_MARKERS_NEVER_STAGED.asked_of_git`.
#[test]
fn a_command_that_stages_no_conflict_passes_by_every_spelling() {
    let r = repo("clean-spelled");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let deep = format!("{}git add -A", "eval ".repeat(20));
    let stopped: Vec<&str> = [
        "cat > /tmp/x <<'E'\ngit add -A\nE",
        "echo 'git status\ngit add -A'",
        "grep -c 'git add -A' f",
        "bash run.sh 'git add -A'",
        "bash -c",
        "bash # git add",
        "git --no-pager stage sub/ok.md",
        "git --no-pager # add",
        "cd sub\ngit add .",
        "(cd sub && git add .)",
        "bash -c 'cd sub && git add .'",
        "eval 'cd sub'; git add .",
        "git status\ngit add sub/ok.md",
        deep.as_str(),
    ]
    .into_iter()
    .filter(|cmd| !run(cmd, at).is_empty())
    .collect();
    assert!(stopped.is_empty(), "{stopped:#?}");
}
