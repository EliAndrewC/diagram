// The decider over a repository; `tests/hooks/test-spec-commit-hooks.sh` proves the built guard.

use std::path::Path;

use serde_json::{json, Value};

use super::{commits, feature_of, judge, strays, Commit, GUARD};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tool::ask;

// The repository is held in memory: no process is started, and the guard's own questions are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

// A clone with two features' specs and a code file, committed clean.
fn repo(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-spec-commit-{tag}"));
    for dir in [
        "specs/open/features/467-guard-hook-correctness",
        "specs/open/features/470-other",
        "rust",
        ".tooling/logs/review-ledger",
    ] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
    }
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    for f in [
        "specs/open/features/467-guard-hook-correctness/spec.md",
        "specs/open/features/470-other/spec.md",
        "rust/a.rs",
        ".tooling/logs/review-ledger/2026-12.md",
    ] {
        std::fs::write(d.join(f), "base\n").unwrap();
    }
    git(&at, &["init", "-q", "-b", "main"]);
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    d.hold(at)
}

fn touch(at: &str, rel: &str) {
    std::fs::write(Path::new(at).join(rel), "changed\n").unwrap();
}

fn run_as(agent: &str, cmd: &str, at: &str) -> Vec<Answer> {
    let mut input = json!({"tool_input": {"command": cmd}, "cwd": at});
    if !agent.is_empty() {
        input["agent_type"] = Value::from(agent);
        input["agent_id"] = Value::from("a1");
    }
    let e = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    judge(&e, &Session::from_input(&e.input), at)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
#[test]
fn a_spec_amend_commit_sweeping_another_features_staged_file_is_refused() {
    let r = repo("sweep");
    let at = r.as_str();
    touch(at, "specs/open/features/467-guard-hook-correctness/spec.md");
    touch(at, "specs/open/features/470-other/spec.md");
    git(
        at,
        &[
            "add",
            "specs/open/features/467-guard-hook-correctness/spec.md",
            "specs/open/features/470-other/spec.md",
        ],
    );
    let cmd = format!("git -C {at} commit -m \"467: the amendment\"");
    let got = run_as("spec-amend", &cmd, at);
    assert!(refused(&got, "specs/open/features/470-other/spec.md"),);
    let limits = refused(&got, "-- specs/open/features/467-guard-hook-correctness/");
    assert!(limits, "{got:?}");
    assert!(refused(&got, "restore --staged"), "{got:?}");
    // the limited commit it names passes, and so does a commit of its own file alone
    let limited =
        format!("git -C {at} commit -m '467: the amendment' -- specs/open/features/467-guard-hook-correctness/");
    assert!(run_as("spec-amend", &limited, at).is_empty());
    git(
        at,
        &[
            "restore",
            "--staged",
            "specs/open/features/470-other/spec.md",
        ],
    );
    assert!(run_as("spec-amend", &cmd, at).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature and WHO_MAY_WRITE_WHERE.ledger_by_tool.
#[test]
fn a_staged_code_file_is_refused_and_the_cycle_s_ledger_goes_by_its_tool() {
    let r = repo("code");
    let at = r.as_str();
    touch(
        at,
        "specs/open/features/467-guard-hook-correctness/tasks.md",
    );
    touch(at, ".tooling/logs/review-ledger/2026-12.md");
    touch(at, "rust/a.rs");
    git(at, &["add", "."]);
    let cmd = format!("cd {at} && git commit -m \"467 T32: the task line aligned\"");
    let got = run_as("spec-cycle", &cmd, at);
    assert!(refused(&got, "  rust/a.rs"), "{got:?}");
    // a git commit of the ledger takes another cycle's uncommitted rows too, so the cycle's rows go by ledger-owed's COMMIT=
    let month = refused(&got, "  .tooling/logs/review-ledger/2026-12.md");
    assert!(month, "{got:?}");
    let by_tool = refused(&got, "COMMIT=\"467 <task>: its ledger rows\"");
    assert!(by_tool, "the refusal names the rows' own commit: {got:?}");
    let ledger_alone =
        format!("git -C {at} commit -m '467 T32: rows' -- .tooling/logs/review-ledger/2026-12.md");
    assert!(refused(
        &run_as("spec-cycle", &ledger_alone, at),
        "make ledger-owed"
    ));
    let tasks_alone = format!(
        "git -C {at} commit -m '467 T32: aligned' -- specs/open/features/467-guard-hook-correctness/tasks.md"
    );
    assert!(run_as("spec-cycle", &tasks_alone, at).is_empty());
    // spec-amend has no ledger of its own, and is not told of the cycle's tool
    let amend = run_as("spec-amend", &cmd, at);
    assert!(
        refused(&amend, "  .tooling/logs/review-ledger/2026-12.md")
            && !refused(&amend, "make ledger-owed")
    );
    // a pathspec outside the feature is refused even with nothing else staged
    let outside = format!("git -C {at} commit -m '467: x' -- rust/a.rs");
    assert!(refused(&run_as("spec-amend", &outside, at), "rust/a.rs"));
}

// Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
#[test]
fn other_sessions_and_agents_and_the_escape_pass() {
    let r = repo("others");
    let at = r.as_str();
    touch(at, "rust/a.rs");
    git(at, &["add", "rust/a.rs"]);
    let cmd = format!("git -C {at} commit -m '467: x'");
    assert!(run_as("", &cmd, at).is_empty(), "the main session");
    assert!(run_as("general-purpose", &cmd, at).is_empty(), "a builder");
    assert!(run_as(
        "spec-amend",
        &format!("SPEC_COMMIT_OK=\"the GM asked\" {cmd}"),
        at
    )
    .is_empty());
    assert!(refused(
        &run_as("spec-amend", &format!("SPEC_COMMIT_OK= {cmd}"), at),
        "SPEC_COMMIT_OK"
    ));
    // a mention of commit in a message or a read is no commit
    assert!(run_as("spec-amend", &format!("git -C {at} log --grep commit"), at).is_empty());
    assert!(run_as("spec-amend", "echo git commit", at).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
#[test]
fn with_no_message_the_one_feature_the_paths_name_is_the_agents() {
    let r = repo("nomsg");
    let at = r.as_str();
    touch(at, "specs/open/features/467-guard-hook-correctness/spec.md");
    git(at, &["add", "-A"]);
    assert!(run_as(
        "spec-amend",
        &format!("git -C {at} commit -F /dev/null"),
        at
    )
    .is_empty());
    touch(at, "specs/open/features/470-other/spec.md");
    git(at, &["add", "-A"]);
    let got = run_as(
        "spec-amend",
        &format!("git -C {at} commit -F /dev/null"),
        at,
    );
    assert!(refused(&got, "No feature"), "{got:?}");
    let words = "-- <the directory of the feature>/\n";
    assert!(refused(&got, words), "{got:?}");
    // -a carries the tracked changes too
    let r2 = repo("all");
    let at2 = r2.as_str();
    touch(at2, "rust/a.rs");
    assert!(run_as(
        "spec-amend",
        &format!("git -C {at2} commit -m '467: x'"),
        at2
    )
    .is_empty());
    assert!(refused(
        &run_as(
            "spec-amend",
            &format!("git -C {at2} commit -am '467: x'"),
            at2
        ),
        "rust/a.rs"
    ));
}

#[test]
fn the_parts_read_as_git_spells_them() {
    assert_eq!(feature_of("467: x").as_deref(), Some("467"));
    assert_eq!(feature_of("467 T32: x").as_deref(), Some("467"));
    assert_eq!(feature_of("4677x"), None);
    assert_eq!(feature_of("fix: x"), None);
    let c = commits(
        "cd /a && git -C b commit -m'467: y' -- specs/x; git status",
        "/w",
    );
    assert_eq!(
        c,
        vec![Commit {
            repo: "/a/b".to_owned(),
            message: Some("467: y".to_owned()),
            args: vec![
                "-m'467: y'".replace('\'', ""),
                "--".into(),
                "specs/x".into()
            ],
        }]
    );
    assert_eq!(
        commits("git commit --message=\"470: z\"", "/w")[0]
            .message
            .as_deref(),
        Some("470: z")
    );
    assert_eq!(
        commits("git commit -am '470: z'", "/w")[0]
            .message
            .as_deref(),
        Some("470: z")
    );
    assert_eq!(
        commits("timeout 9 git commit -qm 'a b'", "/w")[0]
            .message
            .as_deref(),
        Some("a b")
    );
    assert!(
        super::pathspecs(&["-am".into(), "470: z".into(), "--author".into(), "x".into()])
            .is_empty()
    );
    assert!(
        !super::short_flag(&["-mall".into()], "--all", 'a')
            && super::short_flag(&["-qa".into()], "--all", 'a')
    );
    let paths: Vec<String> = [
        "specs/open/features/467-a/spec.md",
        "specs/open/features/4670-b/x",
        "specs/467",
        ".tooling/logs/review-ledger/2026-12.md",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        strays(
            &paths,
            Some("467"),
            &[".tooling/logs/review-ledger/2026-12.md"]
        ),
        vec!["specs/open/features/4670-b/x", "specs/467"]
    );
    assert_eq!(GUARD.name, "spec-commit-hooks");
}

// The readers' remaining branches: a piece shlex cannot split, a `git` with no subcommand, an option before `-m` and a `--`
// before it, a pathspec after `--`, a directory named outside any repository, the guard's entry, a held agent's command that
// commits nothing, and a refusal past ten paths with no message given.
#[test]
fn the_readers_remaining_branches() {
    assert!(commits("echo 'unclosed", "/w").is_empty());
    assert!(commits("git -C sub", "/w").is_empty());
    assert_eq!(
        commits("git commit -a -m '467: x'", "/w")[0]
            .message
            .as_deref(),
        Some("467: x")
    );
    assert_eq!(commits("git commit -- -m x", "/w")[0].message, None);
    assert_eq!(
        super::pathspecs(&["a".into(), "--".into(), "-b".into()]),
        ["a", "-b"]
    );
    assert_eq!(
        super::dir_named("/nonexistent-r118", "999"),
        "<the directory of feature 999>/"
    );
    // a feature named where it stands, and a path read by its feature, in the new layout
    let d = karo_os::tempdir::TempDir::new("spec-commit-moved");
    std::fs::create_dir_all(d.join("specs/open/features/999-x")).unwrap();
    let at = d.to_string_lossy().into_owned();
    assert_eq!(super::dir_named(&at, "999"), "specs/open/features/999-x/");
    let path = "specs/open/features/999-x/plan/01-a.md";
    assert_eq!(super::spec_dir(path), Some("999-x"));
    assert_eq!(super::spec_dir("specs/task-map.tsv"), None);
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": "git commit -m x"}}),
    };
    assert!((GUARD.decide)(&e, &Session::from_input(&e.input)).is_empty());
    assert!(run_as("spec-amend", "ls", "/w").is_empty());
    let c = Commit {
        repo: "/nonexistent-r118".to_owned(),
        message: None,
        args: Vec::new(),
    };
    let bad: Vec<String> = (0..11).map(|i| format!("p{i}")).collect();
    let text = super::refusal(&c, "spec-amend", Some("467"), &[], &bad);
    assert!(text.contains("... and 1 more") && text.contains("467: <the amendment in a line>"));
    // a held agent's extra paths are named beside its spec directory in the commit it is shown
    let text = super::refusal(&c, "spec-amend", Some("467"), &["dev/extra.md"], &bad);
    let words = "-- <the directory of feature 467>/ dev/extra.md\n";
    assert!(text.contains(words), "{text}");
}

// A British word of the table, built so this file carries none bare (the push's delta check reads it).
fn british(stem: &str) -> String {
    format!("{stem}{}r", "ou")
}

// A pass note copied into a spec holds a British spelling in its own prose, which `make quick` would refuse for the whole batch.
// Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
#[test]
fn a_spec_agent_commit_of_a_british_spelling_outside_a_quotation_is_refused() {
    let r = repo("style");
    let at = r.as_str();
    let (neighbors, color, honor) = (british("neighb"), british("col"), british("hon"));
    let pass = "specs/open/features/467-guard-hook-correctness/passes/a.md";
    std::fs::create_dir_all(
        Path::new(at).join("specs/open/features/467-guard-hook-correctness/passes"),
    )
    .unwrap();
    let quoted = format!("The source says \"the {color} of the coat\" and `{honor}`.\n");
    let body = |n: &str| format!("Records 0280 and 0281 (named {n}s) were not opened.\n{quoted}");
    std::fs::write(Path::new(at).join(pass), body(&neighbors)).unwrap();
    git(at, &["add", pass]);
    let cmd = format!(
        "git -C {at} commit -m '467: the passes copied' -- specs/open/features/467-guard-hook-correctness/"
    );
    let got = run_as("spec-amend", &cmd, at);
    let named = format!("{pass}:1: {neighbors}s -> neighbors");
    assert!(refused(&got, &named), "{got:?}");
    // a quotation and a code span keep another's spelling
    assert!(!refused(&got, &color) && !refused(&got, &honor), "{got:?}");
    // the staged commit (no pathspec) reads the index the same way
    let staged = format!("git -C {at} commit -m '467: the passes copied'");
    assert!(refused(&run_as("spec-cycle", &staged, at), &neighbors));
    // corrected, it passes
    std::fs::write(Path::new(at).join(pass), body("neighbor")).unwrap();
    git(at, &["add", pass]);
    assert!(run_as("spec-amend", &cmd, at).is_empty());
    git(at, &["commit", "-q", "-m", "two"]);
    // the working tree's change, under a pathspec
    std::fs::write(Path::new(at).join(pass), format!("{neighbors}\n")).unwrap();
    // request.md is the GM's own writing; the main session's commit is not held
    let request = "specs/open/features/467-guard-hook-correctness/request.md";
    std::fs::write(Path::new(at).join(request), format!("{color}\n")).unwrap();
    git(at, &["add", request]);
    let gm = format!("git -C {at} commit -m '467: request' -- {request}");
    assert!(run_as("spec-amend", &gm, at).is_empty());
    assert!(run_as("", &cmd, at).is_empty());
    assert!(refused(
        &run_as("spec-amend", &cmd, at),
        &format!("{neighbors} -> neighbor\n")
    ));
}

// The task map `specs/task-map.tsv` lies under no feature's directory: it names no commit's feature and is a spec agent's stray,
// never its own feature's path, since the move tool writes it and no spec agent does.
// Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
#[test]
fn the_task_map_file_is_no_feature_s_path() {
    let paths = vec!["specs/task-map.tsv".to_owned()];
    let c = Commit {
        repo: "/w".to_owned(),
        message: None,
        args: Vec::new(),
    };
    assert_eq!(super::feature_for(&c, &paths), None);
    assert_eq!(strays(&paths, Some("489"), &[]), paths);
}

// Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
// Catches a one-word command, a `git -c` setting, a plain flag and a feature directory with no name after its number misread, and what
// `-i` commits beside its paths unseen.
#[test]
fn a_setting_a_plain_flag_a_bare_number_and_an_include_are_read() {
    let c = commits("ls; git -c user.name=x -C b commit -m '467: y'", "/a");
    assert_eq!(c.len(), 1);
    assert_eq!(
        (&*c[0].repo, c[0].message.as_deref()),
        ("/a/b", Some("467: y"))
    );
    let past = commits(
        "git --no-pager --config-env a.b=HOME -C b commit -m x",
        "/a",
    );
    assert_eq!(past.len(), 1);
    assert_eq!(past[0].repo, "/a/b");
    assert_eq!(super::pathspecs(&["-q".into(), "a".into()]), ["a"]);
    assert!(super::short_flag(&["--all".into()], "--all", 'a'));
    assert!(super::of_feature("467", "467") && !super::of_feature("4670", "467"));

    let r = repo("include");
    let at = r.as_str();
    let own = "specs/open/features/467-guard-hook-correctness/spec.md";
    touch(at, own);
    touch(at, "rust/a.rs");
    git(at, &["add", "rust/a.rs"]);
    let only = format!("git -C {at} commit -m '467: x' -- {own}");
    assert!(run_as("spec-amend", &only, at).is_empty());
    let with = format!("git -C {at} commit -i -m '467: x' -- {own}");
    let got = run_as("spec-cycle", &with, at);
    assert!(refused(&got, "rust/a.rs"), "{got:?}");
}
