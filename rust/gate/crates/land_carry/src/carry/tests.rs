// `make carry` brings a builder worktree's commit over by one command. It keeps both sides of a conflict where both added an Occasions
// line, and goes on; it stops on a conflict in code, with the pick standing; and it verifies its end.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool;
use serde_json::json;

use super::super::tests::has;
use super::super::unfinished::{self, refusals};
use super::{cli, end, keep_both, missing, Form, Kind, Said};
use crate::held::{repo, QUICK};
use karo_gate_land_base::testkit::TASKS;

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

// Where the coordinator's tree stands in the develop branch layout around the checkout `root`.
fn coordinator(root: &Path) -> PathBuf {
    root.join(".worktrees").join("coordinator")
}

// Sets the review tier to `builder` in the switch record of [`layout`]'s coordinator tree. `make task-add` writes its plan stub only at
// that tier, so a test of how a stub is carried files its task there.
fn at_builder(root: &Path) {
    karo_os::testkit::knobs::write(
        &coordinator(root),
        &json!({"review-tier": {"state": "builder"}}).to_string(),
    );
}

// Lays the develop branch layout around the checkout `root`: the coordinator's linked worktree ([`coordinator`]) at its HEAD, kept out
// of the checkout's status, and the registry's entry that names it under the reserved holder. The resolver then answers
// [`Shape::Layout`](karo_text::layout::Shape::Layout), and that tree is the one a carry goes into.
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
    let shape = karo_text::layout::Layout::of(root).unwrap().shape();
    assert_eq!(shape, karo_text::layout::Shape::Layout);
}

// A checkout in the develop branch layout ([`layout`]), and a builder's linked worktree beside it.
fn trees(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    trees_in(repo(tag))
}

// [`trees`] in the checkout `root`, of the real git (`e2e`) or held in memory.
fn trees_in((dir, root): (TempDir, PathBuf)) -> (TempDir, PathBuf, PathBuf) {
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

// Commits `files` in `tree`.
fn commit(tree: &Path, subject: &str, files: &[(&str, &str)]) {
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", subject]);
}

// The carry of `from`'s HEAD into `root`: its exit, stdout and stderr.
fn carried(root: &Path, from: &Path) -> (i32, String, String) {
    let said = cli(&[from.to_string_lossy().into_owned()], root);
    (said.code, said.stdout, said.stderr)
}

// The same carry with its conflicts given to every rule, as a filing's are: for a test of what one rule writes.
fn carried_by_every_rule(root: &Path, from: &Path) -> (i32, String, String) {
    commit_by_every_rule(root, from, "HEAD")
}

// [`carried_by_every_rule`] of the commit `sha` that `from` holds.
fn commit_by_every_rule(root: &Path, from: &Path, sha: &str) -> (i32, String, String) {
    let mut said = Said {
        out: String::new(),
        err: String::new(),
    };
    let done = super::carried_by(root, (from, sha), super::Rules::Every, &mut said);
    // an error is said as the command says it
    let code = done.unwrap_or_else(|why| {
        said.warn(&format!("carry: {why}\n"));
        2
    });
    (code, said.out, said.err)
}

#[test]
fn a_clean_carry_is_verified_and_says_so_in_one_line() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carried_by_command.
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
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
    // This test catches a second carry that exits 2 with CHERRY_PICK_HEAD standing. The clone holds a commit the builder's tree lacks,
    // so that the pick's sha is never the builder's: on one parent the two shas are equal where both commits fall in one second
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
    // This test catches a carry that exits 2 with "its continue failed" and the pick standing. The builder's one line is the clone's
    // already, beside another that the clone added at the same place, so keeping both gives the clone's text and the continue has
    // nothing to do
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
        "its 0 non-spec file(s) in HEAD; resolved specs/open/features/451-x/tasks.md (both sides' list lines)\n",
    );
    assert_eq!(refusals(&root), Ok(Vec::new()));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    assert_eq!(std::fs::read_to_string(root.join(TASKS_MD)).unwrap(), ours);
}

#[test]
fn an_occasions_conflict_keeps_both_sides_and_continues() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // each side adds an Occasions line after the same line
    let (_dir, root, builder) = trees("carry-both");
    commit(
        &builder,
        "T269: code",
        &[
            ("rust/detect.rs", "fn detect() {}\n"),
            (TASKS_MD, &with_line("T269")),
        ],
    );
    commit(
        &root,
        "T270 landed here first",
        &[(TASKS_MD, &with_line("T270"))],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "its 1 non-spec file(s) in HEAD; resolved specs/open/features/451-x/tasks.md (both sides' list lines)\n",
    );
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert_eq!(
        tasks,
        TASKS.replace(
            "tooling only\n",
            "tooling only\n- none: T270 - tooling only\n- none: T269 - tooling only\n"
        )
    );
    assert!(root.join("rust/detect.rs").exists());
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
    assert_eq!(git(&root, &["log", "-1", "--format=%s"]), "T269: code");
    assert!(!root.join(".git/karo-carry").exists());
}

#[test]
fn a_code_conflict_stops_with_the_pick_standing_and_nothing_resolved() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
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
    has(&err, "a conflict this command does not resolve, in rust/lib.rs (no rule of `make carry` settles it) - nothing was resolved\n");
    has(&err, "  a cherry-pick is in progress in ");
    has(
        &err,
        "resolve 2 unmerged path(s) (rust/lib.rs specs/open/features/451-x/tasks.md), `git -C ",
    );
    has(&err, "-c core.editor=true cherry-pick --continue`");
    // the pick stands, tasks.md too is left as git left it, and both a landing and a second carry are refused
    assert!(root.join(".git/CHERRY_PICK_HEAD").exists());
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "UU rust/lib.rs\nUU specs/open/features/451-x/tasks.md"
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
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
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
        "specs/open/features/451-x/tasks.md (a hunk both sides changed, not only added to)",
    );
    // each side added the file, so there is no base to merge from
    let (_dir, root, builder) = trees("carry-added");
    commit(
        &builder,
        "b",
        &[("specs/open/features/452-y/tasks.md", "- [ ] T1 b\n")],
    );
    commit(
        &root,
        "c",
        &[("specs/open/features/452-y/tasks.md", "- [ ] T1 c\n")],
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        "specs/open/features/452-y/tasks.md (added by both sides, with no base to merge from)",
    );
    // a plan review's record stands outside git: one that a commit still carries has no rule, and is left to a person by name
    let (_dir, root, builder) = trees("carry-review");
    let review = "specs/open/features/451-x/plan-review.json";
    commit(&builder, "b", &[(review, "{\"b\": 1}\n")]);
    commit(&root, "c", &[(review, "{\"c\": 1}\n")]);
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "specs/open/features/451-x/plan-review.json (");
}

#[test]
fn keep_both_takes_only_list_lines_both_sides_added() {
    let hunk = |ours: &str, base: &str, theirs: &str| {
        format!("top\n<<<<<<< a\n{ours}||||||| o\n{base}=======\n{theirs}>>>>>>> b\nend\n")
    };
    let tasks = |text: &str| keep_both(text, Kind::Tasks);
    // a line of theirs that ours already holds is not doubled, and a continuation line and a blank count as list lines
    assert_eq!(
        tasks(&hunk("- a\n      verify: x\n", "", "- a\n\n- b\n")),
        Ok("top\n- a\n      verify: x\n\n- b\nend\n".to_owned())
    );
    // theirs' continuation line stays with its own list line though ours holds the same words under another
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
    // one list line with different lines under it on each side is a choice left to a hand, but not where only blank lines differ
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
    // a hunk of a request.md that has base lines is no addition by both sides, so it is left to a hand
    let changed = keep_both(&hunk("## a\n", "## old\n", "## b\n"), Kind::Request);
    assert_eq!(
        changed,
        Err("a hunk both sides changed, not only added to".to_owned())
    );
}

// Task `id` put in `tree` as a line at the end of tasks.md and a section at the end of plan.md, committed: a task filed before each was a
// file of its own, as work from before the move still brings one.
fn as_a_line(tree: &Path, id: &str, title: &str) {
    let d = tree.join("specs/open/features/451-x");
    let section = karo_gate_plan::plan::template::section_for(title).replace("{T}", id);
    let line = format!("- [ ] {id} {title}\n      research: rendering\n");
    for (file, text) in [
        ("tasks.md", line),
        ("plan.md", format!("{}\n\n", section.trim_end())),
    ] {
        let was = std::fs::read_to_string(d.join(file)).unwrap();
        // one blank line before the section, whatever the plan ended in
        let gap = if file == "plan.md" && !was.ends_with("\n\n") {
            "\n"
        } else {
            ""
        };
        std::fs::write(d.join(file), was + gap + &text).unwrap();
    }
    git(tree, &["commit", "-qam", title]);
}

// Two builders' trees each hold a task they filed as a line. Each has
// its box at the end of tasks.md and its section stub at the end of plan.md, so the second of the two carries conflicts in
// both files. This test catches a carry that stops on plan.md, and one that drops the second box's research line because the first box
// already holds the same words.
#[test]
fn two_trees_filed_tasks_are_carried_with_both_boxes_and_both_stubs() {
    let (dir, root) = repo("carry-filed");
    commit(
        &root,
        "a plan and a quick",
        &[
            ("Makefile", QUICK),
            (
                "specs/open/features/451-x/plan.md",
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
    for (tree, id, whose) in [(&trees[0], "T10", "first"), (&trees[1], "T11", "second")] {
        let title = format!("[kind: mechanism/tooling] the {whose} tree's find");
        as_a_line(tree, id, &title);
    }
    let (code, out, err) = carried_by_every_rule(&root, &trees[0]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let (code, out, err) = carried_by_every_rule(&root, &trees[1]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "resolved specs/open/features/451-x/plan.md (by section), specs/open/features/451-x/tasks.md (both sides' list lines)\n",
    );
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert!(tasks.ends_with(
        "- [ ] T9 nine\n- [ ] T10 [kind: mechanism/tooling] the first tree's find\n      research: rendering\n- [ ] T11 [kind: mechanism/tooling] the second tree's find\n      research: rendering\n"
    ));
    let plan = std::fs::read_to_string(root.join("specs/open/features/451-x/plan.md")).unwrap();
    let stub = |t: &str| {
        karo_gate_plan::plan::template::section_for("- [ ] T10 [kind: mechanism/tooling] a find")
            .replace("{T}", t)
    };
    for t in ["T10", "T11"] {
        assert_eq!(plan.matches(stub(t).trim_end()).count(), 1, "{t}: {plan}");
    }
    assert!(plan.find("### T10 (").unwrap() < plan.find("### T11 (").unwrap());
    assert_eq!(plan.matches("9. **Done, measured.** <").count(), 2);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn the_end_refuses_a_carry_whose_files_head_does_not_hold() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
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
    // the commit's code is not in HEAD, and nothing has moved since `before`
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
    let (tree, short) = (root.display(), &sha[..10]);
    let way = format!("rust/held.rs\nfinish first what a line above calls unfinished. For a file not held, read its change (`git -C {tree} show {short} -- <file>`): where HEAD has it in another file or another form, nothing is owed; otherwise write it in and commit it, then `make carry COMMIT={short}`, which verifies it\n");
    assert!(said.err.ends_with(&way), "{}", said.err);
    // the same content is committed here already under another commit: held, though the carry moved nothing
    commit(&root, "by hand", &[("rust/held.rs", "fn held() {}\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit),
        Ok((1, Vec::new()))
    );
    // and the command the refusal names then verifies it
    git(&root, &["checkout", "-q", &sha, "--", TASKS_MD]);
    git(&root, &["commit", "-qm", "its task line"]);
    let again = cli(&[String::new(), short.to_owned()], &root);
    assert_eq!((again.code, again.stderr.as_str()), (0, ""));
    has(&again.stdout, "nothing to carry - verified: ");
}

// Has `task` hold `tree` in the repository's pool, as a handout writes it, beside the coordinator's entry.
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

// Runs `make builder-done T=<task> F=9001 MSG=<subject>` in the coordinator's tree and returns the commit it kept on the task's branch.
fn done(root: &Path, task: &str, subject: &str) -> String {
    let args = [task.to_owned(), "9001".to_owned()];
    let said = karo_gate_task_brief::builder_done::cli_with(&args, &coordinator(root), subject, "");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    git(
        root,
        &["rev-parse", &format!("refs/heads/task/9001-{task}")],
    )
}

// The refs that still say a commit waits on its carry: a hand-in's task branches, and the done refs.
fn waiting(root: &Path) -> String {
    git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/karo/done",
            "refs/heads/task",
        ],
    )
}

// The sequence that `make builder-done` exists for. It commits a pool tree's work and releases the tree; the tree is handed out again,
// detached at a HEAD of the coordinator's tree that has moved on; and only then comes the carry, which finds the commit by nothing but
// the ref that kept it, every reflog being expired and every unreachable object pruned. The handout is played by the git step it takes
// (`bring` of `builder_tree`), because `make builder-tree` would start the sampler from its own program, which here
// is the test's. A second done commit is then carried with no tree named. Each carry that ends verified, whether it carried, picked
// nothing or found the commit in HEAD's history, deletes the ref that said the commit waits.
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
        "; no longer waiting on its carry: refs/heads/task/9001-T01\n",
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
    assert_eq!(waiting(&root), "refs/heads/task/9001-T03");
    let said = cli(&[String::new(), twice.clone()], &tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "already holds its changes - nothing to carry");
    has(
        &said.stdout,
        "; no longer waiting on its carry: refs/heads/task/9001-T03\n",
    );
    assert_eq!(waiting(&root), "");
    // a done commit that is itself in HEAD's history: said, and its ref spent
    git(&tree, &["update-ref", "refs/karo/done/9001-T04", "HEAD"]);
    let said = cli(&[String::new(), "HEAD".to_owned()], &tree);
    assert_eq!(said.code, 0);
    has(
        &said.stdout,
        "history - nothing to carry; no longer waiting on its carry: refs/karo/done/9001-T04\n",
    );
    // a commit given with no tree named must be one that the carry's own tree holds
    let said = cli(&[String::new(), "no-such".to_owned()], &tree);
    assert_eq!(said.code, 2);
    has(
        &said.stderr,
        &format!("{} holds no commit no-such\n", tree.display()),
    );
}

// A commit kept on the branch of a two-task handout waits on its carry as one under a done ref does: the carry's verified end deletes
// the branch and says so.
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

// A carry run in another linked worktree, a pool tree or a builder's scratch, must not spend the ref of a done commit that the
// coordinator's tree still waits on. Refs are shared by every worktree, so spending it there would lose the commit from `make
// builder-trees`. Only a carry in the coordinator's tree, which the registry names, spends it. One in the main checkout does not.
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
        "still waiting on its carry into {}, which this tree is not: refs/heads/task/9001-T01 kept\n",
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
    assert_eq!(waiting(&root), "refs/heads/task/9001-T01");
    // the carry in the coordinator's tree spends it
    let said = cli(&[String::new(), sha], &tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        "; no longer waiting on its carry: refs/heads/task/9001-T01\n",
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
            "usage: karo-gate land --carry [--no-commit [--stacked]] <tree> [<commit>]"
        ));
    }
    let said = cli(
        &[builder.to_string_lossy().into_owned(), "no-such".to_owned()],
        &root,
    );
    assert_eq!(said.code, 2);
    has(&said.stderr, "holds no commit no-such\nusage: ");
    // run from a directory in no git tree
    let said = cli(&[builder.to_string_lossy().into_owned()], &dir);
    assert_eq!(said.code, 2);
    has(&said.stderr, "carry: ");
    has(&said.stderr, "is no git tree");
    let _ = unfinished::git(&root, &["status"]);
}

mod appended;
mod blank;
mod claims_rows;
mod decided;
mod e2e;
mod ended;
mod files;
mod generated;
mod held;
mod joined;
mod no_commit;
mod notes;
mod opening;
mod overlap;
mod pick;
mod predecessor;
mod rolled_twice;
mod spec;
mod tasks_union;
mod union;

// Would catch: a stop's words naming a side that did nothing, or saying one side did what both did.
#[test]
fn a_file_a_stage_lacks_is_said_by_what_the_sides_did() {
    assert_eq!(super::lacking([false, true, true]), super::BOTH_ADDED);
    assert_eq!(super::lacking([true, false, false]), super::BOTH_GONE);
    for one in [
        [true, true, false],
        [true, false, true],
        [false, true, false],
        [false, false, true],
    ] {
        assert_eq!(super::lacking(one), super::ONE_SIDE, "{one:?}");
    }
    // a tasks.md the clone deleted and the builder edited
    let (_dir, root, builder) = trees("carry-deleted");
    commit(&builder, "b", &[(TASKS_MD, &with_line("T269"))]);
    git(&root, &["rm", "-q", "--", TASKS_MD]);
    git(&root, &["commit", "-qm", "c"]);
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        &format!("{TASKS_MD} (added or deleted by one side) - nothing was resolved\n"),
    );
}

// Would catch: a stop that says nothing was resolved, where the archive's rule has already written and staged its index.
#[test]
fn a_stop_names_what_the_archive_s_rule_had_staged() {
    let (_dir, root, builder) = trees("carry-archive-staged");
    archive_beside_code(&root, &builder);
    let (code, _, err) = carried_by_every_rule(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        &format!(") - its rule already resolved and staged {ARCHIVE}\n"),
    );
    assert!(!err.contains("nothing was resolved"), "{err}");
    assert_eq!(
        git(&root, &["diff", "--name-only", "--diff-filter=U"]),
        "rust/lib.rs"
    );
}

const ARCHIVE: &str = "specs/open/features/451-x/archive/index.json";

// Two sides that conflict in a feature's archive index, whose rule runs first, and in a code file no rule resolves.
fn archive_beside_code(root: &Path, builder: &Path) {
    let side = |tree: &Path, v: u8, code: &str| {
        let index = format!("{{\"parts\": {{}}, \"v\": {v}}}\n");
        commit(tree, "a side", &[(ARCHIVE, &index), ("rust/lib.rs", code)]);
    };
    commit(
        root,
        "the base",
        &[(ARCHIVE, "{\"parts\": {}, \"v\": 0}\n")],
    );
    git(builder, &["merge", "-q", "--ff-only", "main"]);
    side(builder, 1, "fn builder() {}\n");
    side(root, 2, "fn clone() {}\n");
}

// An archive whose index is not JSON cannot be read by the rule: the whole resolution stops on it, and nothing is resolved.
#[test]
fn an_archive_the_rule_cannot_read_stops_the_resolution() {
    let (_dir, root, _builder) = trees("carry-archive-bad");
    commit(
        &root,
        "a bad index",
        &[("specs/open/features/451-x/archive/index.json", "not json")],
    );
    let note = "specs/open/features/451-x/archive/INDEX.md".to_owned();
    let got = super::resolve_all(&root, &[note], "HEAD", Form::Commit).unwrap();
    let stops = got.unwrap_err();
    assert!(
        stops[0].starts_with("specs/open/features/451-x/archive/index.json (stage 0 is not JSON")
    );
}

// The commit form's clean pick whose own commit fails, its signing program refusing, is an error that names the pick's commit.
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

// A pick that the clean form did not apply but the committed pick does, with no conflict standing, goes on to the verified end.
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

// Two trees each add to a task's section in the same part of a plan that was split into `plan/` parts. The part conflicts, and the
// carry merges it by section as it does plan.md, keeping both.
#[test]
fn a_rolled_over_part_both_trees_changed_is_merged_by_section() {
    let (dir, root) = repo("carry-part");
    let part = "specs/open/features/451-x/plan/01-t9.md";
    let base = "<!-- Part 1 -->\n\n### T9 (nine)\n\nnine words\n\n### T10 (ten)\n\nten words\n";
    commit(&root, "a part", &[("Makefile", QUICK), (part, base)]);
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
    let (code, out, err) = carried_by_every_rule(&root, &trees[0]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let (code, out, err) = carried_by_every_rule(&root, &trees[1]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "resolved specs/open/features/451-x/plan/01-t9.md (by section)",
    );
    let merged = std::fs::read_to_string(root.join(part)).unwrap();
    let both = merged.contains("from one") && merged.contains("from two");
    let ok = both && merged.starts_with("<!-- Part 1 -->\n\n### T9 (nine)");
    assert!(ok, "{merged}");
}
