//! `make carry` (451 T292): a builder worktree's commit carried by one command - a both-sides-added Occasions conflict and a
//! plan-review.json conflict kept both and continued, a code conflict stopped with the pick standing, and the end verified.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::builder_pool;
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::tests::has;
use super::super::unfinished::tests::{repo, TASKS};
use super::super::unfinished::{self, refusals};
use super::{cli, end, keep_both, missing, Form, Kind, Said};

const REVIEW: &str = "specs/451-x/plan-review.json";
const TASKS_MD: &str = "specs/451-x/tasks.md";

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

/// A plan review record holding one more task's verdict.
fn record(task: Option<&str>) -> String {
    let mut tasks = json!({"T1": {"verdict": "CLEAR", "reviewed": "2026-11-25"}});
    if let Some(t) = task {
        tasks[t] = json!({"verdict": "CLEAR", "reviewed": "2026-11-26"});
    }
    serde_json::to_string_pretty(&json!({"tasks": tasks})).unwrap() + "\n"
}

/// The coordinator's tree of the develop branch layout around the checkout `root`: `<root>/.worktrees/coordinator`.
fn coordinator(root: &Path) -> PathBuf {
    root.join(".worktrees").join("coordinator")
}

/// The review tier set to `builder` in the switch record of [`layout`]'s coordinator tree (`Layout::switch_home`): there `make
/// task-add` still writes its plan stub, which past it it leaves out (484 T56), so a test of the stub's carry files at that tier.
fn at_builder(root: &Path) {
    put(
        &coordinator(root),
        l7r_shared::switches::FILE,
        &json!({"review-tier": {"state": "builder"}}).to_string(),
    );
}

/// The develop branch layout around the checkout `root` (476 T32): the coordinator's linked worktree ([`coordinator`]) at its HEAD,
/// kept out of the checkout's status, and the registry's entry naming it under the reserved holder, so the resolver answers
/// [`Shape::Layout`](l7r_shared::layout::Shape::Layout) and the carry's tree is that one.
fn layout(root: &Path) {
    put(root, ".git/info/exclude", "/.worktrees/\n");
    let tree = coordinator(root);
    git(
        root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let entry = builder_pool::Tree {
        tree,
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&root.join(".git"), &[entry]).unwrap();
    let shape = l7r_shared::layout::Layout::of(root).unwrap().shape();
    assert_eq!(shape, l7r_shared::layout::Shape::Layout);
}

/// A checkout with a record in the develop branch layout ([`layout`]), and a builder's linked worktree beside it.
fn trees(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    put(&root, REVIEW, &record(None));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the record"]);
    layout(&root);
    let builder = dir.join("builder");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "builder",
            &builder.to_string_lossy(),
        ],
    );
    (dir, root, builder)
}

/// A commit of `files` in `tree`.
fn commit(tree: &Path, subject: &str, files: &[(&str, &str)]) {
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", subject]);
}

/// The carry of `from`'s HEAD into `root`: its exit, stdout and stderr.
fn carried(root: &Path, from: &Path) -> (i32, String, String) {
    let said = cli(&[from.to_string_lossy().into_owned()], root);
    (said.code, said.stdout, said.stderr)
}

#[test]
fn a_clean_carry_is_verified_and_says_so_in_one_line() {
    let (_dir, root, builder) = trees("carry-clean");
    commit(
        &builder,
        "T270: code",
        &[
            ("rust/held.rs", "fn held() {}\n"),
            (TASKS_MD, &with_line("T270")),
        ],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out.lines().count(), 1);
    has(&out, " - verified: nothing in progress, nothing unmerged, nothing staged, its 1 non-spec file(s) in HEAD\n");
    assert_eq!(git(&root, &["log", "-1", "--format=%s"]), "T270: code");
}

#[test]
fn a_commit_carried_twice_changes_nothing_and_leaves_no_pick_standing() {
    // RED FIRST (451 T304, 2026-11-26): before `skipped_empty`, the second carry here exits 2 with CHERRY_PICK_HEAD standing, every
    // run. The clone holds a commit the builder's tree lacks, as a real clone does, so the pick's sha is never the builder's; the
    // test this replaces had both on one parent and passed only while the commit and its pick fell in one wall second
    let (_dir, root, builder) = trees("carry-twice");
    commit(
        &root,
        "the clone's own",
        &[("rust/own.rs", "fn own() {}\n")],
    );
    commit(
        &builder,
        "T270: code",
        &[
            ("rust/held.rs", "fn held() {}\n"),
            (TASKS_MD, &with_line("T270")),
        ],
    );
    assert_eq!(carried(&root, &builder).0, 0);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_ne!(head, git(&builder, &["rev-parse", "HEAD"]));
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out.lines().count(), 1);
    has(&out, " already holds its changes - nothing to carry - verified: nothing in progress, nothing unmerged, nothing staged, its 1 non-spec file(s) in HEAD\n");
    assert_eq!(refusals(&root), Ok(Vec::new()));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn a_commit_in_heads_history_is_not_picked() {
    let (_dir, root, builder) = trees("carry-history");
    commit(
        &builder,
        "T270: code",
        &[("rust/held.rs", "fn held() {}\n")],
    );
    git(&root, &["merge", "-q", "--ff-only", "builder"]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""));
    has(&out, "'s history - nothing to carry\n");
}

#[test]
fn lines_kept_from_both_sides_that_equal_ours_end_as_an_empty_pick_skipped() {
    // RED FIRST (451 T304): before `skipped_empty` this exits 2, "its continue failed", the pick standing. The builder's one line
    // is already the clone's, beside another the clone added at the same place: both kept is ours, so the continue has nothing
    let (_dir, root, builder) = trees("carry-ours");
    commit(&builder, "T269", &[(TASKS_MD, &with_line("T269"))]);
    let ours = TASKS.replace(
        "tooling only\n",
        "tooling only\n- none: T270 - tooling only\n- none: T269 - tooling only\n",
    );
    commit(&root, "both lines here", &[(TASKS_MD, &ours)]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        " already holds its changes - nothing to carry - verified: ",
    );
    has(
        &out,
        "its 0 non-spec file(s) in HEAD; resolved specs/451-x/tasks.md (both sides' list lines)\n",
    );
    assert_eq!(refusals(&root), Ok(Vec::new()));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    assert_eq!(std::fs::read_to_string(root.join(TASKS_MD)).unwrap(), ours);
}

#[test]
fn an_occasions_conflict_and_a_record_conflict_keep_both_sides_and_continue() {
    // RED FIRST (2026-11-26): with `resolve_all` answering every path a stop, this carry exits 2 on `specs/451-x/tasks.md`
    // the shape of 20347702fc against be3f3a248b's parent: each side's Occasions line added after the same line, and each side's
    // verdict added to the record, whose merge driver this tree's git config does not define
    let (_dir, root, builder) = trees("carry-both");
    commit(
        &builder,
        "T269: code",
        &[
            ("rust/detect.rs", "fn detect() {}\n"),
            (TASKS_MD, &with_line("T269")),
            (REVIEW, &record(Some("T269"))),
        ],
    );
    commit(
        &root,
        "T270 landed here first",
        &[
            (TASKS_MD, &with_line("T270")),
            (REVIEW, &record(Some("T270"))),
        ],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "its 1 non-spec file(s) in HEAD; resolved specs/451-x/plan-review.json (the record's merge), specs/451-x/tasks.md (both sides' list lines)\n");
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert_eq!(
        tasks,
        TASKS.replace(
            "tooling only\n",
            "tooling only\n- none: T270 - tooling only\n- none: T269 - tooling only\n"
        )
    );
    let review: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(REVIEW)).unwrap()).unwrap();
    for t in ["T1", "T269", "T270"] {
        assert_eq!(review["tasks"][t]["verdict"], "CLEAR", "{t}");
    }
    assert!(root.join("rust/detect.rs").exists());
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
    assert_eq!(git(&root, &["log", "-1", "--format=%s"]), "T269: code");
    assert!(!root.join(".git/l7r-carry").exists());
}

#[test]
fn a_code_conflict_stops_with_the_pick_standing_and_nothing_resolved() {
    let (_dir, root, builder) = trees("carry-code");
    commit(
        &builder,
        "T269: code",
        &[
            ("rust/lib.rs", "fn builder() {}\n"),
            (TASKS_MD, &with_line("T269")),
        ],
    );
    commit(
        &root,
        "the clone's own edit",
        &[
            ("rust/lib.rs", "fn clone() {}\n"),
            (TASKS_MD, &with_line("T270")),
        ],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, out.as_str()), (2, ""));
    has(&err, "carry: STOPPED - ");
    has(&err, "a conflict this command does not resolve, in rust/lib.rs (a line that is not prose: `fn a() {}`) - nothing was resolved\n");
    has(&err, "  a cherry-pick is in progress in ");
    has(
        &err,
        "resolve 2 unmerged path(s) (rust/lib.rs specs/451-x/tasks.md), `git -C ",
    );
    has(&err, "-c core.editor=true cherry-pick --continue`");
    // the pick stands, tasks.md too is left as git left it, and a landing or a second carry is refused
    assert!(root.join(".git/CHERRY_PICK_HEAD").exists());
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "UU rust/lib.rs\nUU specs/451-x/tasks.md"
    );
    assert_eq!(refusals(&root).unwrap().len(), 1);
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "carry: refused - nothing carried; ");
    has(
        &err,
        "holds unfinished work:\n  a cherry-pick is in progress in ",
    );
}

#[test]
fn a_tasks_conflict_that_is_not_both_sides_adding_stops() {
    // both sides rewrote one task's line
    let (_dir, root, builder) = trees("carry-changed");
    commit(
        &builder,
        "b",
        &[(
            TASKS_MD,
            &TASKS.replace("T9 nine", "T9 nine, the builder's"),
        )],
    );
    commit(
        &root,
        "c",
        &[(TASKS_MD, &TASKS.replace("T9 nine", "T9 nine, the clone's"))],
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        "specs/451-x/tasks.md (both sides changed one task's block differently: - [ ] T9 nine)",
    );
    // each side added the file: no base to merge from
    let (_dir, root, builder) = trees("carry-added");
    commit(&builder, "b", &[("specs/452-y/tasks.md", "- [ ] T1 b\n")]);
    commit(&root, "c", &[("specs/452-y/tasks.md", "- [ ] T1 c\n")]);
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "specs/452-y/tasks.md (added or deleted by one side)");
    // a record that is not JSON on one side
    let (_dir, root, builder) = trees("carry-not-json");
    commit(&builder, "b", &[(REVIEW, "{ not json b\n")]);
    commit(&root, "c", &[(REVIEW, "{ not json c\n")]);
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "specs/451-x/plan-review.json (a side is not JSON)");
}

#[test]
fn keep_both_takes_only_list_lines_both_sides_added() {
    let hunk = |ours: &str, base: &str, theirs: &str| {
        format!("top\n<<<<<<< a\n{ours}||||||| o\n{base}=======\n{theirs}>>>>>>> b\nend\n")
    };
    let tasks = |text: &str| keep_both(text, Kind::Tasks);
    // theirs' line ours already holds is not doubled; a continuation line and a blank are list lines
    assert_eq!(
        tasks(&hunk("- a\n      verify: x\n", "", "- a\n\n- b\n")),
        Ok("top\n- a\n      verify: x\n\n- b\nend\n".to_owned())
    );
    // RED FIRST (451 T289): theirs' continuation line stays with its own list line though ours holds the same words under another
    assert_eq!(
        tasks(&hunk(
            "- [ ] T10 a\n      research: rendering\n",
            "",
            "      orphan\n- [ ] T11 b\n      research: rendering\n"
        )),
        Ok("top\n- [ ] T10 a\n      research: rendering\n      orphan\n- [ ] T11 b\n      research: rendering\nend\n".to_owned())
    );
    assert_eq!(
        tasks(&hunk("- a\n", "- old\n", "- b\n")),
        Err("a hunk both sides changed, not only added to".to_owned())
    );
    assert_eq!(
        tasks(&hunk("- a\n", "", "A paragraph.\n")),
        Err("an added line that is no list line: A paragraph.".to_owned())
    );
    // one list line with different lines under it on each side is a choice, left to a hand; blank lines apart are not
    assert_eq!(
        tasks(&hunk(
            "- a\n      verify: x\n",
            "",
            "- a\n      verify: y\n"
        )),
        Err("both sides added one list line with different lines under it: - a".to_owned())
    );
    assert_eq!(
        tasks(&hunk("- a\n\n      x\n", "", "- a\n\n      y\n")),
        Ok("top\n- a\n\n      x\n\n      y\nend\n".to_owned())
    );
    assert_eq!(tasks("no conflict\n"), Ok("no conflict\n".to_owned()));
    // a request.md's hunk with base lines is no tick's to settle: left to a hand
    let changed = keep_both(&hunk("## a\n", "## old\n", "## b\n"), Kind::Request);
    assert_eq!(
        changed,
        Err("a hunk both sides changed, not only added to".to_owned())
    );
}

/// A task filed in `tree` by the real `make task-add` and committed: what it printed. Its title carries its own kind tag, which
/// `make task-add` asks of every box (477 T343).
fn filed(tree: &Path, title: &str) -> String {
    let said = l7r_gate_task::task_add::cli(&["451".to_owned()], tree, title);
    assert_eq!(said.code, 0, "{}", said.stderr);
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", title]);
    said.stdout
}

/// RED FIRST (451 T289, 2026-11-26): two builders' trees each file a task they found with `make task-add` - two ids, by the
/// reservation both read (451 T255) - each appending its box to the end of tasks.md and its section stub to the end of plan.md, as
/// feature 451's files take them. Carried one after the other, the second conflicts in both files. On the old code the carry stopped
/// on plan.md ("not a tasks.md or plan-review.json of a feature"); with plan.md let through, the second box came out without its
/// research line, dropped as a line the first box already held.
#[test]
fn two_trees_filed_tasks_are_carried_with_both_boxes_and_both_stubs() {
    let (dir, root) = repo("carry-filed");
    commit(
        &root,
        "a plan and a quick",
        &[
            ("Makefile", "quick:\n\t@true\n"),
            (
                "specs/451-x/plan.md",
                "# Plan\n\n### T9 (nine)\n\nIts words.\n",
            ),
        ],
    );
    layout(&root);
    at_builder(&root);
    let trees: Vec<PathBuf> = ["one", "two"]
        .iter()
        .map(|name| {
            let tree = dir.join(name);
            git(
                &root,
                &["worktree", "add", "-q", "-b", name, &tree.to_string_lossy()],
            );
            tree
        })
        .collect();
    has(
        &filed(&trees[0], "[kind: local/tooling] the first tree's find"),
        "T10 filed",
    );
    has(
        &filed(&trees[1], "[kind: local/tooling] the second tree's find"),
        "T11 filed",
    );
    let (code, out, err) = carried(&root, &trees[0]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let (code, out, err) = carried(&root, &trees[1]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "resolved specs/451-x/plan.md (by section), specs/451-x/tasks.md (both sides' list lines)\n",
    );
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert!(tasks.ends_with(
        "- [ ] T9 nine\n- [ ] T10 [kind: local/tooling] the first tree's find\n      research: rendering\n- [ ] T11 [kind: local/tooling] the second tree's find\n      research: rendering\n"
    ));
    let plan = std::fs::read_to_string(root.join("specs/451-x/plan.md")).unwrap();
    let stub = |t: &str| l7r_gate_plan::plan::template::TEMPLATE.replace("{T}", t);
    for t in ["T10", "T11"] {
        assert_eq!(plan.matches(stub(t).trim_end()).count(), 1, "{t}: {plan}");
    }
    assert!(plan.find("### T10 (").unwrap() < plan.find("### T11 (").unwrap());
    assert_eq!(plan.matches("8. **The budget.** One landing.").count(), 2);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn another_clones_commit_is_fetched_and_one_out_of_reach_is_refused() {
    let (dir, root, _builder) = trees("carry-fetch");
    let other = dir.join("other");
    git(
        &dir,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &other.to_string_lossy(),
        ],
    );
    git(&other, &["config", "user.email", "t@t"]);
    git(&other, &["config", "user.name", "t"]);
    commit(
        &other,
        "another clone's",
        &[("rust/other.rs", "fn other() {}\n")],
    );
    let (code, out, err) = carried(&root, &other);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(root.join("rust/other.rs").exists());
    // a commit on no branch HEAD reaches: named, it cannot be fetched
    git(&other, &["checkout", "-q", "-b", "aside", "HEAD~1"]);
    commit(&other, "aside", &[("rust/aside.rs", "fn aside() {}\n")]);
    let aside = git(&other, &["rev-parse", "HEAD"]);
    git(&other, &["checkout", "-q", "main"]);
    let said = cli(&[other.to_string_lossy().into_owned(), aside], &root);
    assert_eq!(said.code, 2);
    has(&said.stderr, "so it cannot be fetched from there\n");
}

#[test]
fn a_pick_that_cannot_start_or_continue_is_stopped_with_gits_words() {
    // an uncommitted edit of the clone's in the pick's way: git refuses to start, nothing is in progress
    let (_dir, root, builder) = trees("carry-in-the-way");
    commit(&builder, "b", &[("rust/lib.rs", "fn builder() {}\n")]);
    put(&root, "rust/lib.rs", "fn half_done() {}\n");
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "carry: STOPPED - ");
    has(&err, "git cherry-pick said: error: ");
    assert!(!root.join(".git/CHERRY_PICK_HEAD").exists());
    // a continue the tree's commit hook refuses: the conflicts resolved and staged, the pick standing
    let (_dir, root, builder) = trees("carry-hook");
    commit(&builder, "b", &[(TASKS_MD, &with_line("T269"))]);
    commit(&root, "c", &[(TASKS_MD, &with_line("T270"))]);
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    l7r_gate_core::write_executable(
        &root.join(".git/hooks/pre-commit"),
        "#!/bin/sh\necho the hook says no >&2\nexit 1\n",
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "its continue failed: the hook says no");
    has(
        &err,
        "(CHERRY_PICK_HEAD, 1 staged path(s) uncommitted) - finish it: `git -C ",
    );
}

#[test]
fn the_end_refuses_a_carry_whose_files_head_does_not_hold() {
    let (_dir, root, builder) = trees("carry-end");
    commit(
        &builder,
        "b",
        &[
            ("rust/held.rs", "fn held() {}\n"),
            (TASKS_MD, &with_line("T270")),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    // T270's landing: the commit's code not in HEAD, nothing moved since `before`
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit),
        Ok((1, vec!["rust/held.rs".to_owned()]))
    );
    let mut said = Said {
        out: String::new(),
        err: String::new(),
    };
    assert_eq!(end(&root, &sha, &head, &[], &mut said), Ok(1));
    has(&said.err, "carry: NOT VERIFIED - ");
    has(
        &said.err,
        "HEAD does not hold the carried commit's rust/held.rs\n",
    );
    // the same content already committed here under another commit: held, though the carry moved nothing
    commit(&root, "by hand", &[("rust/held.rs", "fn held() {}\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit),
        Ok((1, Vec::new()))
    );
}

/// `tasks` hold `tree` in the repository's pool, as a handout writes it, beside the coordinator's entry.
fn hold(root: &Path, tree: &Path, task: &str) {
    let held = builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    let common = root.join(".git");
    let mut pool = builder_pool::read_all(&common);
    pool.retain(builder_pool::Tree::coordinator);
    pool.push(held);
    builder_pool::write(&common, &pool).unwrap();
}

/// `make builder-done T=<task> F=9001 MSG=<subject>` run in the coordinator's tree: the commit it kept under the task's ref.
fn done(root: &Path, task: &str, subject: &str) -> String {
    let args = [task.to_owned(), "9001".to_owned()];
    let said = l7r_gate_task::builder_done::cli_with(&args, &coordinator(root), subject, "");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    git(root, &["rev-parse", &format!("refs/l7r/done/9001-{task}")])
}

/// The done refs the repository still keeps.
fn waiting(root: &Path) -> String {
    git(
        root,
        &["for-each-ref", "--format=%(refname)", "refs/l7r/done"],
    )
}

/// THE SEQUENCE `make builder-done` EXISTS FOR (451 T394): a pool tree's work committed and the tree released by it, the tree
/// handed out again - brought, detached, to a HEAD of the coordinator's tree that has moved on - and only then the carry, which finds the commit
/// by nothing but the ref that kept it (every reflog expired, every unreachable object pruned). The handout is the git step a
/// handout takes (`builder_tree`'s `bring`), not `make builder-tree`: that command starts the pre-warm and the sampler from its
/// own program, which here is the test's. Then a second done commit carried with no tree named, and each carry's verified end -
/// carried, an empty pick, a commit already in HEAD's history - deleting the ref that said the commit waits (451 T397).
#[test]
fn a_done_commit_is_carried_by_its_ref_after_its_tree_went_to_the_next_task() {
    let (_dir, root, builder) = trees("carry-done");
    // a pool tree stands on no branch
    git(&builder, &["checkout", "-q", "--detach"]);
    hold(&root, &builder, "T01");
    put(&builder, "rust/held.rs", "fn held() {}\n");
    put(&builder, TASKS_MD, &with_line("T270"));
    let sha = done(&root, "T01", "9001 T01: the build half");
    let pool = builder_pool::read(&root.join(".git"));
    assert!(pool.iter().any(|t| t.tree == builder && t.free()));
    assert!(!builder.join("rust/held.rs").exists());
    // the coordinator's tree moves on and the pool tree goes to its next task
    let tree = coordinator(&root);
    commit(&tree, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let head = git(&tree, &["rev-parse", "HEAD"]);
    git(&builder, &["checkout", "-q", "-f", "--detach", &head]);
    hold(&root, &builder, "T02");
    put(&builder, "rust/next.rs", "fn next() {}\n");
    git(&root, &["reflog", "expire", "--expire=now", "--all"]);
    git(&root, &["gc", "-q", "--prune=now"]);
    let said = cli(
        &[builder.to_string_lossy().into_owned(), sha.clone()],
        &tree,
    );
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, &format!("carry: {} carried into", &sha[..10]));
    has(
        &said.stdout,
        "; no longer waiting on its carry: refs/l7r/done/9001-T01\n",
    );
    assert_eq!(waiting(&root), "");
    assert_eq!(
        std::fs::read_to_string(tree.join("rust/held.rs")).unwrap(),
        "fn held() {}\n"
    );
    assert_eq!(
        git(&tree, &["log", "-1", "--format=%s"]),
        "9001 T01: the build half"
    );
    // the next task's work in the tree is untouched by the carry, and its own done commit is carried with no tree named
    assert_eq!(git(&builder, &["status", "--porcelain"]), "?? rust/next.rs");
    let next = done(&root, "T02", "9001 T02: the next task");
    let said = cli(&[String::new(), next.clone()], &tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        &format!("carry: {} carried into", &next[..10]),
    );
    assert!(tree.join("rust/next.rs").exists());
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert_eq!(waiting(&root), "");
    // a done commit whose changes reached HEAD by another route: the pick comes out empty, and its ref is spent all the same
    hold(&root, &builder, "T03");
    put(&builder, "rust/twice.rs", "fn twice() {}\n");
    let twice = done(&root, "T03", "9001 T03: fixed in two places");
    commit(
        &tree,
        "the same fix, landed by the coordinator",
        &[("rust/twice.rs", "fn twice() {}\n")],
    );
    assert_eq!(waiting(&root), "refs/l7r/done/9001-T03");
    let said = cli(&[String::new(), twice.clone()], &tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "already holds its changes - nothing to carry");
    has(
        &said.stdout,
        "; no longer waiting on its carry: refs/l7r/done/9001-T03\n",
    );
    assert_eq!(waiting(&root), "");
    // a done commit HEAD's history holds as itself: said, and its ref spent
    git(&tree, &["update-ref", "refs/l7r/done/9001-T04", "HEAD"]);
    let said = cli(&[String::new(), "HEAD".to_owned()], &tree);
    assert_eq!(said.code, 0);
    has(
        &said.stdout,
        "history - nothing to carry; no longer waiting on its carry: refs/l7r/done/9001-T04\n",
    );
    // a commit no tree need be named for is still one the carry's tree must hold
    let said = cli(&[String::new(), "no-such".to_owned()], &tree);
    assert_eq!(said.code, 2);
    has(
        &said.stderr,
        &format!("{} holds no commit no-such\n", tree.display()),
    );
}

/// RED FIRST (463 T153, step 9's unit B2f): a commit kept on its handout's two-task branch (D5) waits on its carry as one under a
/// done ref does - the carry's verified end deletes the branch where it deletes the done ref, and says so.
#[test]
fn a_carry_s_verified_end_deletes_the_task_branch_that_kept_its_commit() {
    let (_dir, root, _builder) = trees("carry-branch");
    let tree = coordinator(&root);
    git(
        &tree,
        &["update-ref", "refs/heads/task/9001-T05+T06", "HEAD"],
    );
    let said = cli(&[String::new(), "HEAD".to_owned()], &tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        "history - nothing to carry; no longer waiting on its carry: refs/heads/task/9001-T05+T06\n",
    );
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
}

/// RED FIRST (451 T404): a carry run in a linked worktree - a pool tree, a builder's scratch - kept the ref of a done commit the
/// clone still waits on only until its verified end, which deleted it in every worktree (refs are shared), so `make builder-trees`
/// lost sight of the commit. It is spent only where the carry runs in the carry's tree: since 463 T047 the coordinator's
/// (`/diagram/.worktrees/coordinator`, the registry's entry), never the main checkout that holds the common directory (476 T32
/// folded that test in here, the old shape's clone gone).
#[test]
fn a_carry_outside_the_coordinator_s_tree_keeps_the_done_ref_it_still_waits_on() {
    let (dir, root, builder) = trees("carry-elsewhere");
    let tree = coordinator(&root);
    git(&builder, &["checkout", "-q", "--detach"]);
    hold(&root, &builder, "T01");
    put(&builder, "rust/held.rs", "fn held() {}\n");
    let sha = done(&root, "T01", "9001 T01: the build half");
    let scratch = dir.join("scratch");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &scratch.to_string_lossy(),
        ],
    );
    let kept = format!(
        "still waiting on its carry into {}, which this tree is not: refs/l7r/done/9001-T01 kept\n",
        tree.display()
    );
    // carried into the scratch tree, then found in its history, then carried into the main checkout: the ref stays each time
    for said in [
        cli(&[String::new(), sha.clone()], &scratch),
        cli(&[String::new(), sha.clone()], &scratch),
        cli(&[String::new(), sha.clone()], &root),
    ] {
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        has(&said.stdout, &kept);
    }
    assert_eq!(waiting(&root), "refs/l7r/done/9001-T01");
    // the carry in the coordinator's tree spends it
    let said = cli(&[String::new(), sha], &tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        "; no longer waiting on its carry: refs/l7r/done/9001-T01\n",
    );
    assert_eq!(waiting(&root), "");
}

#[test]
fn the_arguments_are_checked() {
    let (dir, root, builder) = trees("carry-args");
    for args in [
        vec![],
        vec![String::new()],
        vec![String::new(), String::new()],
        vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
        vec!["--no-commit".to_owned()],
    ] {
        let said = cli(&args, &root);
        assert_eq!(said.code, 2);
        assert!(said.stderr.starts_with(
            "usage: l7r-gate land --carry [--no-commit [--stacked]] <tree> [<commit>]"
        ));
    }
    let said = cli(
        &[builder.to_string_lossy().into_owned(), "no-such".to_owned()],
        &root,
    );
    assert_eq!(said.code, 2);
    has(&said.stderr, "holds no commit no-such\nusage: ");
    // run where there is no git tree
    let said = cli(&[builder.to_string_lossy().into_owned()], &dir);
    assert_eq!(said.code, 2);
    has(&said.stderr, "carry: ");
    has(&said.stderr, "is no git tree");
    let _ = unfinished::git(&root, &["status"]);
}

mod blank;
mod ended;
mod files;
mod held;
mod no_commit;
mod notes;
mod opening;
mod overlap;
mod predecessor;
mod record;
mod rolled_twice;
mod spec;
mod tasks_union;
mod union;

/// A feature's archive the rule cannot read (its index not JSON): the whole resolution stops on it, nothing resolved.
#[test]
fn an_archive_the_rule_cannot_read_stops_the_resolution() {
    let (_dir, root, _builder) = trees("carry-archive-bad");
    commit(
        &root,
        "a bad index",
        &[("specs/451-x/archive/index.json", "not json")],
    );
    let note = "specs/451-x/archive/INDEX.md".to_owned();
    let got = super::resolve_all(&root, &[note], "HEAD", Form::Commit).unwrap();
    let stops = got.unwrap_err();
    // read as the pick of HEAD (477 T462: the index merged clean), the side not JSON named
    let want = "specs/451-x/archive/index.json (HEAD's is not JSON";
    assert!(stops[0].starts_with(want), "{stops:?}");
}

/// The commit form's clean pick whose own commit fails (a signing program that refuses): an error naming the pick's commit.
#[test]
fn a_clean_pick_whose_commit_fails_is_an_error() {
    let (_dir, root, builder) = trees("carry-pick-unsigned");
    commit(
        &builder,
        "T270: code",
        &[("rust/held.rs", "fn held() {}\n")],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    git(&root, &["config", "commit.gpgsign", "true"]);
    git(&root, &["config", "gpg.program", "false"]);
    let why = super::taken::picked(&root, &sha).unwrap_err();
    assert!(why.starts_with(&format!("the commit of {sha}'s pick failed: ")));
}

/// 464 T155: a pick the clean form did not apply but the committed pick does (no conflict standing) goes on to the verified end.
#[test]
fn a_committed_pick_with_no_conflict_after_the_clean_form_declined_is_carried() {
    let (_dir, root, builder) = trees("carry-committed-clean");
    commit(
        &builder,
        "T271: code",
        &[("rust/clean.rs", "fn clean() {}\n")],
    );
    super::taken::NOT_PICKED.set(true);
    let (code, out, err) = carried(&root, &builder);
    super::taken::NOT_PICKED.set(false);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(root.join("rust/clean.rs").exists());
}

/// 477 T329: a plan rolled over into `plan/` parts (477 T238) - two trees each adding to a task's section in the same part conflict
/// there, and the carry merges the part by section as it does plan.md, keeping both.
#[test]
fn a_rolled_over_part_both_trees_changed_is_merged_by_section() {
    let (dir, root) = repo("carry-part");
    let part = "specs/451-x/plan/01-t9.md";
    let base = "<!-- Part 1 -->\n\n### T9 (nine)\n\nnine words\n\n### T10 (ten)\n\nten words\n";
    commit(
        &root,
        "a part",
        &[("Makefile", "quick:\n\t@true\n"), (part, base)],
    );
    layout(&root);
    at_builder(&root);
    let mut trees = Vec::new();
    for (name, add) in [
        ("one", "### T10 Approach (checklist part A)\n\nfrom one\n"),
        ("two", "### T11 (eleven)\n\nfrom two\n"),
    ] {
        let tree = dir.join(name);
        git(
            &root,
            &["worktree", "add", "-q", "-b", name, &tree.to_string_lossy()],
        );
        commit(
            &tree,
            &format!("{name}'s section"),
            &[(part, &format!("{base}\n{add}"))],
        );
        trees.push(tree);
    }
    let (code, out, err) = carried(&root, &trees[0]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let (code, out, err) = carried(&root, &trees[1]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "resolved specs/451-x/plan/01-t9.md (by section)");
    let merged = std::fs::read_to_string(root.join(part)).unwrap();
    let both = merged.contains("from one") && merged.contains("from two");
    let ok = both && merged.starts_with("<!-- Part 1 -->\n\n### T9 (nine)");
    assert!(ok, "{merged}");
}

/// 477 T330: a tasks.md rolled over into `tasks/` parts - two trees each adding a box to the same part conflict there, and the carry
/// merges the part as it does tasks.md, both sides' list lines kept.
#[test]
fn a_rolled_over_tasks_part_both_trees_changed_keeps_both_sides_boxes() {
    let (dir, root) = repo("carry-tasks-part");
    let part = "specs/451-x/tasks/01-t09.md";
    let base = "<!-- Part 1 -->\n\n- [ ] T09 nine\n      research: rendering\n- [ ] T10 ten\n      research: rendering\n";
    commit(
        &root,
        "a part",
        &[("Makefile", "quick:\n\t@true\n"), (part, base)],
    );
    layout(&root);
    at_builder(&root);
    let mut trees = Vec::new();
    for (name, add) in [
        ("one", "- [ ] T11 from one\n      research: rendering\n"),
        ("two", "- [ ] T12 from two\n      research: rendering\n"),
    ] {
        let tree = dir.join(name);
        git(
            &root,
            &["worktree", "add", "-q", "-b", name, &tree.to_string_lossy()],
        );
        commit(
            &tree,
            &format!("{name}'s box"),
            &[(part, &format!("{base}{add}"))],
        );
        trees.push(tree);
    }
    let (code, out, err) = carried(&root, &trees[0]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let (code, out, err) = carried(&root, &trees[1]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "resolved specs/451-x/tasks/01-t09.md (both sides' list lines)",
    );
    let merged = std::fs::read_to_string(root.join(part)).unwrap();
    let both = merged.contains("T11 from one") && merged.contains("T12 from two");
    let ok = both && merged.starts_with("<!-- Part 1 -->\n\n- [ ] T09 nine");
    assert!(ok, "{merged}");
}
