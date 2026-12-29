// The carry's no-commit form: a commit is applied onto HEAD by the carry's rules and left uncommitted. Its end is verified by a check
// of its own: nothing in progress, nothing unmerged, and the commit's non-spec files in the working tree. The carry's own end cannot
// serve, since it asks that nothing be staged.

use std::fmt::Write as _;
use std::path::Path;

use super::super::super::tests::has;
use super::super::super::unfinished::asked;
use super::super::apply::{apply, left, verified, Applied};
use super::super::Form;
use super::{archive_beside_code, cli, commit, git, trees, with_line, ARCHIVE, TASKS_MD};

// The exit, stdout and stderr of the no-commit apply of `from`'s HEAD onto `root` through the command line.
fn applied(root: &Path, from: &Path) -> (i32, String, String) {
    let words = [
        "--no-commit".to_owned(),
        from.to_string_lossy().into_owned(),
    ];
    let said = cli(&words, root);
    (said.code, said.stdout, said.stderr)
}

fn head(tree: &Path) -> String {
    git(tree, &["rev-parse", "HEAD"])
}

#[test]
fn a_clean_apply_is_left_staged_uncommitted_and_verified() {
    // This test catches an end that refuses for the staged `rust/held.rs`, which is how this form leaves its work by design
    let (_dir, root, builder) = trees("apply-clean");
    commit(
        &root,
        "the clone's own",
        &[("rust/own.rs", "fn own() {}\n")],
    );
    commit(
        &builder,
        "T05: code",
        &[
            ("rust/held.rs", "fn held() {}\n"),
            (TASKS_MD, &with_line("T05")),
        ],
    );
    let base = head(&root);
    let (code, out, err) = applied(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "applied onto ");
    has(&out, "'s HEAD, uncommitted (the no-commit form) - verified: nothing in progress, nothing unmerged, its 1 non-spec file(s) in the working tree\n");
    assert_eq!(head(&root), base);
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "A  rust/held.rs\nM  specs/open/features/451-x/tasks.md"
    );
    // nothing stands to continue or skip, since a -n pick writes no marker
    assert!(!root.join(".git/CHERRY_PICK_HEAD").exists());
    let sha = head(&builder);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(1)));
}

#[test]
fn a_commit_the_clone_holds_is_applied_by_its_sha_alone_and_its_done_ref_kept() {
    // the command as a crate below this one calls it, which cannot call `apply` in process: `land --carry --no-commit "" <sha>`, for
    // the commit that a done ref keeps. The ref is never spent here, because the hand-in that follows supersedes it
    let (_dir, root, builder) = trees("apply-sha");
    commit(&builder, "T05: code", &[("rust/held.rs", "fn held() {}\n")]);
    let sha = head(&builder);
    let kept = "refs/karo/done/451-T05";
    git(&root, &["update-ref", kept, &sha]);
    let base = head(&root);
    let said = cli(
        &["--no-commit".to_owned(), String::new(), sha.clone()],
        &root,
    );
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(
        &said.stdout,
        "uncommitted (the no-commit form) - verified: ",
    );
    assert_eq!(head(&root), base);
    assert_eq!(git(&root, &["rev-parse", kept]), sha);
}

#[test]
fn a_file_the_commit_deletes_is_held_where_the_working_tree_lacks_it() {
    let (_dir, root, builder) = trees("apply-delete");
    git(&builder, &["rm", "-q", "rust/lib.rs"]);
    git(&builder, &["commit", "-qm", "T05: lib.rs gone"]);
    let sha = head(&builder);
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Verified {
            files: 1,
            resolved: Vec::new()
        })
    );
    assert!(!root.join("rust/lib.rs").exists());
    // The base lacks the file already that the commit deletes, so the pick changes nothing against HEAD. The file is held by its
    // content: it is absent in the working tree as in the commit, for which `rev-parse -q --verify <sha>:<path>` answers `(1, "")`
    let (_dir, root, builder) = trees("apply-delete-gone");
    git(&builder, &["rm", "-q", "rust/lib.rs"]);
    commit(
        &builder,
        "T05: lib.rs gone",
        &[("rust/held.rs", "fn held() {}\n")],
    );
    git(&root, &["rm", "-q", "rust/lib.rs"]);
    git(&root, &["commit", "-qm", "gone here first"]);
    let sha = head(&builder);
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Verified {
            files: 2,
            resolved: Vec::new()
        })
    );
}

#[test]
fn an_empty_apply_verifies_with_nothing_staged() {
    // every change is in HEAD already: a -n pick exits 0, stages nothing and leaves nothing standing
    let (_dir, root, builder) = trees("apply-empty");
    commit(&builder, "T05: code", &[("rust/held.rs", "fn held() {}\n")]);
    commit(
        &root,
        "the same, by hand",
        &[("rust/held.rs", "fn held() {}\n")],
    );
    let sha = head(&builder);
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Verified {
            files: 1,
            resolved: Vec::new()
        })
    );
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn the_carry_s_rules_resolve_a_no_commit_apply_s_conflicts() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // each side adds an Occasions line after the same line
    let (_dir, root, builder) = trees("apply-rules");
    commit(
        &builder,
        "T05: code",
        &[
            ("rust/detect.rs", "fn detect() {}\n"),
            (TASKS_MD, &with_line("T05")),
        ],
    );
    commit(&root, "T06 here first", &[(TASKS_MD, &with_line("T06"))]);
    let (code, out, err) = applied(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "in the working tree; resolved specs/open/features/451-x/tasks.md (both sides' list lines)\n",
    );
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "A  rust/detect.rs\nM  specs/open/features/451-x/tasks.md"
    );
    assert_eq!(git(&root, &["log", "-1", "--format=%s"]), "T06 here first");
}

// A tasks.md of the open boxes named, each with its research line unless `bare` lists it.
fn boxes(ids: &[&str], bare: &[&str]) -> String {
    let mut out = "# Tasks\n\n".to_owned();
    for id in ids {
        let _ = writeln!(out, "- [ ] T{id} a task");
        if !bare.contains(id) {
            out += "      research: rendering\n";
        }
    }
    out
}

#[test]
fn a_tasks_md_git_merged_cleanly_beside_a_conflict_takes_its_boxes_lines_from_the_applied_commit() {
    // The plan conflicts and is resolved by section, the tasks merge cleanly, and the clone's T2 is bare. This test catches a
    // resolution that reads the applied side from `CHERRY_PICK_HEAD`, which a -n pick never writes, and so leaves T2 bare
    let plan = "specs/open/features/451-x/plan.md";
    let stubs = |ids: &[&str]| {
        let mut out = "# Plan\n\n## Task sections\n\n".to_owned();
        for id in ids {
            let _ = write!(out, "### T{id} (task {id}'s title)\n\nstub {id}\n\n");
        }
        out
    };
    let (_dir, root, builder) = trees("apply-boxes");
    commit(
        &root,
        "the spec",
        &[
            (TASKS_MD, &boxes(&["1", "2", "9"], &[])),
            (plan, &stubs(&["1", "2"])),
        ],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T4 filed",
        &[
            (TASKS_MD, &boxes(&["1", "2", "9", "4"], &[])),
            (plan, &stubs(&["1", "2", "4"])),
        ],
    );
    commit(
        &root,
        "T2 withdrawn, T3 filed",
        &[
            (TASKS_MD, &boxes(&["3", "1", "2", "9"], &["2"])),
            (plan, &stubs(&["1"])),
        ],
    );
    let (code, out, err) = applied(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "; resolved specs/open/features/451-x/plan.md (by section), specs/open/features/451-x/tasks.md (a bare box's lines restored)\n");
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert_eq!(tasks, boxes(&["3", "1", "2", "9", "4"], &[]));
}

#[test]
fn a_tasks_md_of_an_apply_git_merged_wholly_cleanly_takes_its_boxes_lines_from_the_applied_commit()
{
    // with no conflict at all, the bare T2 must still be given its line back
    let (_dir, root, builder) = trees("apply-boxes-clean");
    commit(
        &root,
        "the tasks",
        &[(TASKS_MD, &boxes(&["1", "2", "9"], &[]))],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T4 filed",
        &[(TASKS_MD, &boxes(&["1", "2", "9", "4"], &[]))],
    );
    commit(
        &root,
        "T3 filed, T2 bare",
        &[(TASKS_MD, &boxes(&["3", "1", "2", "9"], &["2"]))],
    );
    let (code, out, err) = applied(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved specs/open/features/451-x/tasks.md (a bare box's lines restored)\n",
    );
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert_eq!(tasks, boxes(&["3", "1", "2", "9", "4"], &[]));
}

#[test]
fn a_code_conflict_is_left_in_the_tree_named_and_verified_once_resolved_by_hand() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let (_dir, root, builder) = trees("apply-code");
    commit(
        &builder,
        "T05: code",
        &[
            ("rust/lib.rs", "fn builder() {}\n"),
            ("rust/held.rs", "fn held() {}\n"),
            (TASKS_MD, &with_line("T05")),
        ],
    );
    commit(
        &root,
        "the clone's own edit",
        &[
            ("rust/lib.rs", "fn clone() {}\n"),
            (TASKS_MD, &with_line("T06")),
        ],
    );
    let sha = head(&builder);
    let (code, out, err) = applied(&root, &builder);
    assert_eq!((code, out.as_str()), (2, ""));
    has(&err, "carry: STOPPED - ");
    // the refusal must name tasks.md beside rust/lib.rs, the one path no rule resolves: the rules resolve all or none, so tasks.md
    // is left unmerged too
    has(&err, " uncommitted, with a conflict this command does not resolve - the paths left unmerged: rust/lib.rs (both sides changed the passage at `fn a() {}`), specs/open/features/451-x/tasks.md (its rule would resolve it; left with the rest) - resolve each, `git -C ");
    has(
        &err,
        "add -- <path>`, and nothing to continue or commit (the no-commit form's caller commits)\n",
    );
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "A  rust/held.rs\nUU rust/lib.rs\nUU specs/open/features/451-x/tasks.md"
    );
    // what a resumed hand-in asks: unmerged, said in this form's words, which never tell it to commit; then resolved by hand to the
    // clone's own text, the builder's change dropped; then to the builder's
    let unmerged = verified(&root, &sha, &[]).unwrap().unwrap_err();
    assert_eq!(unmerged.len(), 1);
    has(&unmerged[0], "2 path(s) unmerged in ");
    has(
        &unmerged[0],
        " (rust/lib.rs specs/open/features/451-x/tasks.md) - resolve each and `git -C ",
    );
    has(
        &unmerged[0],
        "committing nothing: the no-commit form's caller commits",
    );
    std::fs::write(root.join("rust/lib.rs"), "fn clone() {}\n").unwrap();
    std::fs::write(root.join(TASKS_MD), with_line("T06")).unwrap();
    git(&root, &["add", "--", "rust/lib.rs", TASKS_MD]);
    let dropped = verified(&root, &sha, &[]).unwrap().unwrap_err();
    assert_eq!(
        dropped,
        ["the working tree does not hold the applied commit's rust/lib.rs"]
    );
    std::fs::write(root.join("rust/lib.rs"), "fn builder() {}\nfn clone() {}\n").unwrap();
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(2)));
}

#[test]
fn unfinished_work_no_commit_and_a_pick_that_cannot_start_are_refused() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.unfinished_refused.
    let (_dir, root, builder) = trees("apply-refused");
    commit(
        &builder,
        "T05: code",
        &[("rust/lib.rs", "fn builder() {}\n")],
    );
    let sha = head(&builder);
    // each outcome of the apply here must be a refusal
    let refused = |r: Result<Applied, String>| {
        let said = format!("{r:?}");
        assert!(said.starts_with("Ok(Refused("), "{said}");
        said
    };
    has(
        &refused(apply(&root, "no-such-ref", false)),
        " holds no commit no-such-ref",
    );
    // an unstaged edit stands in the pick's way: git refuses to start, and nothing is unmerged
    std::fs::write(root.join("rust/lib.rs"), "fn local() {}\n").unwrap();
    has(
        &refused(apply(&root, &sha, false)),
        "git cherry-pick -n said: ",
    );
    // a staged change is unfinished work
    git(&root, &["add", "--", "rust/lib.rs"]);
    has(
        &refused(apply(&root, &sha, false)),
        " holds unfinished work: 1 staged path(s)",
    );
    let (code, _, err) = applied(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "carry: refused - nothing applied: ");
    // a commit the tree cannot find is the carry's own refusal
    let (code, _, err) = applied(&root, &root.join("no-tree"));
    assert_eq!(code, 2);
    has(&err, "holds no commit HEAD");
}

#[test]
fn a_not_verified_apply_exits_1_and_says_what_failed() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let (_dir, root, builder) = trees("apply-unverified");
    commit(
        &builder,
        "T05: code",
        &[("rust/lib.rs", "fn builder() {}\n")],
    );
    let mut said = super::Said {
        out: String::new(),
        err: String::new(),
    };
    // An end that does not verify is NotVerified, and keeps the list of what the rules resolved, with which a resume asks the end again.
    // No apply in a scratch repository reaches it, since a -n pick that exits 0 leaves its files in the working tree, so the end's
    // answer is handed in.
    let ruled = vec!["docs/a.md (both sides' words)".to_owned()];
    let fails = super::super::apply::ended(Err(vec!["a reason".to_owned()]), ruled.clone());
    let want = Applied::NotVerified {
        fails: vec!["a reason".to_owned()],
        resolved: ruled,
    };
    assert_eq!(fails, want);
    assert_eq!(
        super::super::apply::told(&root, &head(&builder), &fails, &mut said),
        1
    );
    let (tree, sha) = (root.display(), head(&builder));
    let short = &sha[..10];
    let way = format!(" uncommitted:\n  a reason\nfinish first what a line above calls unfinished. For a file not held, read its change (`git -C {tree} show {short} -- <file>`): where the tree has it in another file or another form, nothing is owed; otherwise write it in and `git add` it, committing nothing, then `make carry-stacked COMMIT={short}`, which verifies it (a handout that puts the tree back names its own way)\n");
    assert!(said.err.ends_with(&way), "{}", said.err);
    // the command it names, once the change is written in and staged
    super::put(&root, "rust/lib.rs", "fn builder() {}\n");
    git(&root, &["add", "rust/lib.rs"]);
    let words = ["--no-commit", "--stacked", "", short].map(str::to_owned);
    let again = super::super::cli(&words, &root);
    assert_eq!((again.code, again.stderr.as_str()), (0, ""));
    // what a no-commit pick says to do next once its page was regenerated by hand
    assert_eq!(
        Form::NoCommit.then(),
        "nothing to continue (the no-commit form commits nothing)"
    );
}

#[test]
fn a_stacked_apply_lays_a_second_commit_over_the_first_s_staged_paths() {
    // A repair of several changes, or a bundle whose tasks each have a done commit, is handed out by one no-commit apply for each
    // commit, each laid onto the staged paths of the last. `--stacked` allows those paths, as `git cherry-pick -n` does
    let (_dir, root, builder) = trees("apply-stacked");
    commit(&builder, "T01: one", &[("rust/a.rs", "fn a() {}\n")]);
    let one = head(&builder);
    commit(
        &builder,
        "T02: two",
        &[
            ("rust/a.rs", "fn a() {}\nfn b() {}\n"),
            ("rust/c.rs", "fn c() {}\n"),
        ],
    );
    let two = head(&builder);
    let base = head(&root);
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let first = cli(&words(&["--no-commit", "", &one]), &root);
    assert_eq!((first.code, first.stderr.as_str()), (0, ""));
    // without the flag the second is refused for the first's staged path, and nothing is applied
    let plain = cli(&words(&["--no-commit", "", &two]), &root);
    assert_eq!(plain.code, 2);
    has(&plain.stderr, "carry: refused - nothing applied: ");
    has(&plain.stderr, "1 staged path(s) stand uncommitted");
    let stacked = cli(&words(&["--no-commit", "--stacked", "", &two]), &root);
    assert_eq!(
        (stacked.code, stacked.stderr.as_str()),
        (0, ""),
        "{}",
        stacked.stdout
    );
    has(
        &stacked.stdout,
        "its 2 non-spec file(s) in the working tree",
    );
    assert_eq!(head(&root), base);
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "A  rust/a.rs\nA  rust/c.rs"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("rust/a.rs")).unwrap(),
        "fn a() {}\nfn b() {}\n"
    );
    // `--stacked` allows staged paths alone: a pick in progress or an unmerged path is refused as it is without the flag
    std::fs::write(root.join(".git/CHERRY_PICK_HEAD"), format!("{two}\n")).unwrap();
    let held = cli(&words(&["--no-commit", "--stacked", "", &two]), &root);
    assert_eq!(held.code, 2);
    has(&held.stderr, "a cherry-pick is in progress in ");
    // the flag is the no-commit form's alone
    let alone = cli(&words(&["--stacked", "", &two]), &root);
    assert_eq!(alone.code, 2);
    has(
        &alone.stderr,
        "usage: karo-gate land --carry [--no-commit [--stacked]]",
    );
}

// Those of the `diff` commands among `asked` that read the whole tree, with no pathspec after `--`, each as its arguments joined.
fn tree_wide(asked: &[Vec<String>]) -> Vec<String> {
    asked
        .iter()
        .filter(|a| a.iter().any(|w| w == "diff") && !a.iter().any(|w| w == "--"))
        .map(|a| a.join(" "))
        .collect()
}

#[test]
fn the_apply_asks_git_one_tree_wide_question_before_the_pick_and_one_after() {
    // A `diff` with no pathspec looks at every tracked file, which takes over 100 ms in a tree of tens of thousands of files. So the
    // only question about the whole tree is one of the index (`diff --cached`), asked once before the pick and once after, and the
    // change of the applied files against HEAD is asked of those files alone.
    let (_dir, root, builder) = trees("apply-asks");
    commit(
        &builder,
        "T594: code",
        &[("rust/held.rs", "fn held() {}\n")],
    );
    let sha = head(&builder);
    let (applied, every) = asked(|| apply(&root, &sha, false));
    assert!(
        matches!(applied, Ok(Applied::Verified { files: 1, .. })),
        "{applied:?}"
    );
    let index = "diff --cached --name-status --no-renames";
    assert_eq!(tree_wide(&every), [index, index], "{every:?}");
    let (end, every) = asked(|| verified(&root, &sha, &[]));
    assert_eq!(end, Ok(Ok(1)));
    assert_eq!(tree_wide(&every), [index], "{every:?}");
    // the question about the applied files, asked by pathspec
    has(
        &every
            .iter()
            .map(|a| a.join(" "))
            .collect::<Vec<_>>()
            .join("\n"),
        "--literal-pathspecs diff --name-only --no-renames HEAD -- rust/held.rs",
    );
}

// Three real texts of a tasks.md: the parent of a change that files T126, that change, which was then ejected, and the tip its repair
// applied it onto again, where T126 still stood because an eject's revert keeps `specs/`.
const R70: [&str; 3] = [
    include_str!("../fixtures/t134-tasks/tasks.md.parent"),
    include_str!("../fixtures/t134-tasks/tasks.md.commit"),
    include_str!("../fixtures/t134-tasks/tasks.md.base"),
];
const R70_TASKS: &str = "specs/open/features/464-develop-to-main-tier/tasks.md";

// How many lines of `text` open with `- [ ] <id> ` or `- [x] <id> `.
fn boxed(text: &str, id: &str) -> usize {
    text.lines()
        .filter(|l| {
            [" ", "x", "X"]
                .iter()
                .any(|b| l.starts_with(&format!("- [{b}] {id} ")))
        })
        .count()
}

// The clone stands at `parent`'s tasks.md, a builder commits `commit`'s over it, and the clone moves on to `base`'s. Returns the sha of
// the builder's commit.
fn re_applied(
    tag: &str,
    [parent, commit_text, base]: [&str; 3],
) -> (karo_os::tempdir::TempDir, std::path::PathBuf, String) {
    let (dir, root, builder) = trees(tag);
    commit(&root, "the parent", &[(R70_TASKS, parent)]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "464 T124: the ejected change",
        &[(R70_TASKS, commit_text), ("rust/held.rs", "fn held() {}\n")],
    );
    commit(
        &root,
        "develop's tip, the change ejected",
        &[(R70_TASKS, base)],
    );
    let sha = head(&builder);
    (dir, root, sha)
}

#[test]
fn a_re_applied_change_files_no_task_line_the_base_already_holds() {
    // the text merge is clean, and by itself adds T126's box a second time after T128 while the first stands
    let (_dir, root, sha) = re_applied("apply-r70", R70);
    let root = &root;
    assert_eq!(boxed(R70[2], "T126"), 1);
    let applied = apply(root, &sha, false);
    let Ok(Applied::Verified { files: 1, resolved }) = applied else {
        panic!("{applied:?}")
    };
    let text = std::fs::read_to_string(root.join(R70_TASKS)).unwrap();
    assert_eq!(boxed(&text, "T126"), 1, "{text}");
    // the box's research line went with it, so the file is the base's whole
    assert_eq!(text, R70[2]);
    assert_eq!(
        resolved,
        [format!(
            "{R70_TASKS} (a task line the base holds, dropped: T126)"
        )]
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "A  rust/held.rs");
}

#[test]
fn a_re_applied_tick_and_a_taken_id_with_other_words_are_kept() {
    // A box that the change ticks is no second line of it. A box whose id the base holds with other words is another task, which the
    // apply must not drop: spec-lint's duplicate-id check names it
    let parent = boxes(&["1", "2"], &[]);
    let ticked = parent.replace("- [ ] T1 ", "- [x] T1 ");
    let commit_text = format!("{ticked}- [ ] T3 the change's own\n      research: rendering\n");
    let base = format!("{parent}- [ ] T3 another task filed under T3\n      research: rendering\n");
    let (_dir, root, sha) = re_applied("apply-r70-kept", [&parent, &commit_text, &base]);
    let root = &root;
    let applied = apply(root, &sha, false);
    let Ok(Applied::Verified { resolved, .. }) = applied else {
        panic!("{applied:?}")
    };
    assert!(
        !resolved.iter().any(|r| r.contains("dropped")),
        "{resolved:?}"
    );
    let text = std::fs::read_to_string(root.join(R70_TASKS)).unwrap();
    assert_eq!((boxed(&text, "T1"), boxed(&text, "T3")), (1, 2), "{text}");
    has(&text, "- [x] T1 ");
}

#[test]
fn the_commit_form_files_no_task_line_the_base_already_holds() {
    // the commit form of the carry drops the second box too, though a plain cherry-pick would commit the clean pick at once
    let (_dir, root, sha) = re_applied("carry-r70", R70);
    let root = &root;
    let said = cli(&[String::new(), sha.clone()], root);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        &format!("resolved {R70_TASKS} (a task line the base holds, dropped: T126)"),
    );
    let text = git(root, &["show", &format!("HEAD:{R70_TASKS}")]);
    assert_eq!(boxed(&text, "T126"), 1, "{text}");
    assert_eq!(text + "\n", R70[2]);
    // one commit with the builder's author and subject, and nothing left staged or standing
    assert_eq!(
        git(root, &["log", "-1", "--format=%an %at %s"]),
        git(root, &["log", "-1", "--format=%an %at %s", &sha])
    );
    assert_eq!(git(root, &["rev-list", "--count", "HEAD^..HEAD"]), "1");
    assert_eq!(
        git(root, &["show", "--name-only", "--format=", "HEAD"]),
        "rust/held.rs"
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

// The sides of a repair whose task was archived meanwhile. The ejected change filed T641's box after T647 in tasks.md. T641 was then
// ticked and moved to tasks-done.md, so the base that the change is applied onto again holds it in the archive alone. The box's
// words are abridged.
const R105_TASKS: &str = "specs/open/features/462-efficiency-backlog/tasks.md";
const R105_DONE: &str = "specs/open/features/462-efficiency-backlog/tasks-done.md";
const R105_T641: &str = "T641 [bugfix] flaky lane test runner::tests::a_staged_hand_in_starts_the_correctness_tier_s_runner_and_nothing_else_does (rust/gate/crates/lane/src/runner/tests.rs:553): red 1 of 16 whole-crate runs";

// The clone stands at the parent's tasks.md, a builder commits the filing of T641 over it, and the clone moves on to T641 ticked and
// archived. Returns the sha of the builder's commit.
fn r105(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf, String) {
    let (dir, root, builder) = trees(tag);
    let parent = "# Tasks\n\n- [ ] T647 git starts still unretried\n      research: rendering\n";
    commit(
        &root,
        "the parent",
        &[
            (R105_TASKS, parent),
            (
                R105_DONE,
                "# Done\n\n- [x] T640 a tick\n      research: rendering\n",
            ),
        ],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let filed = format!("{parent}- [ ] {R105_T641}\n      research: rendering\n");
    commit(
        &builder,
        "462 T637: the ejected change, its task-add filing T641",
        &[(R105_TASKS, &filed), ("rust/held.rs", "fn held() {}\n")],
    );
    let archived = format!(
        "# Done\n\n- [x] T640 a tick\n      research: rendering\n- [x] {R105_T641}\n      research: rendering\n"
    );
    commit(
        &root,
        "develop's tip: T641 ticked and archived",
        &[(R105_TASKS, parent), (R105_DONE, &archived)],
    );
    let sha = head(&builder);
    (dir, root, sha)
}

#[test]
fn a_re_applied_change_revives_no_box_the_base_archived() {
    // This test catches a check that reads HEAD's tasks.md alone: T641, ticked and archived, would look absent, its box would come
    // back open, and spec-lint would find the id on two task lines
    let (_dir, root, sha) = r105("apply-r105");
    let root = &root;
    let applied = apply(root, &sha, false);
    let Ok(Applied::Verified { resolved, .. }) = applied else {
        panic!("{applied:?}")
    };
    let text = std::fs::read_to_string(root.join(R105_TASKS)).unwrap();
    let done = std::fs::read_to_string(root.join(R105_DONE)).unwrap();
    assert_eq!(
        (boxed(&text, "T641"), boxed(&done, "T641")),
        (0, 1),
        "{text}"
    );
    assert_eq!(
        resolved,
        [format!(
            "{R105_TASKS} (a task line the base holds, dropped: T641)"
        )]
    );
    // the commit form does the same
    let (_dir, root, sha) = r105("carry-r105");
    let said = cli(&[String::new(), sha], &root);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let text = git(&root, &["show", &format!("HEAD:{R105_TASKS}")]);
    assert_eq!(boxed(&text, "T641"), 0, "{text}");
}

// The builder's tree stood where T67 was not filed yet, and was built on an uncommitted diff that files it, so its commit files T67's
// open box and plan stub. The base meanwhile withdrew T67, its box ticked with `Withdrawn ...` and its stub removed, and filed T68.
// `withdrawn_here` says which side holds the withdrawal: the base, or the applied commit with the base's T67 open. Returns the sha of
// the builder's commit.
fn withdrawn(
    tag: &str,
    withdrawn_here: bool,
) -> (karo_os::tempdir::TempDir, std::path::PathBuf, String) {
    use karo_gate_plan::plan::template::stubs;
    let (dir, root, builder) = trees(tag);
    let plan_md = R70_TASKS.replace("tasks.md", "plan.md");
    let (parent, plan) = (boxes(&["66"], &[]), "# Plan\n\n".to_owned());
    commit(
        &root,
        "the parent",
        &[(R70_TASKS, &parent), (&plan_md, &plan)],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let open = format!("{parent}- [ ] T67 a task\n      research: rendering\n");
    let gone = format!("{parent}- [x] T67 a task Withdrawn 2026-12-02: covered by r135\n      research: rendering\n");
    let filed = format!("{plan}{}", stubs("T67")[1]);
    let (theirs, ours) = if withdrawn_here {
        (&open, &gone)
    } else {
        (&gone, &open)
    };
    let (their_plan, our_plan) = if withdrawn_here {
        (&filed, &plan)
    } else {
        (&plan, &filed)
    };
    commit(
        &builder,
        "470 T35: built on 468 T66's diff",
        &[
            (R70_TASKS, theirs),
            (&plan_md, their_plan),
            ("rust/held.rs", "fn held() {}\n"),
        ],
    );
    let ours = format!("{ours}- [ ] T68 the open units\n      research: rendering\n");
    let our_plan = format!("{our_plan}{}", stubs("T68")[1]);
    commit(
        &root,
        "staging's tip",
        &[(R70_TASKS, &ours), (&plan_md, &our_plan)],
    );
    let sha = head(&builder);
    (dir, root, sha)
}

#[test]
fn a_withdrawn_box_is_never_revived_by_the_other_side_s_open_copy() {
    // The words of a withdrawn box are those of the open one with ` Withdrawn ...` appended. This test catches a check that takes them
    // for another task, and so leaves the open box and its stub beside the withdrawal
    for (n, withdrawn_here) in [true, false].into_iter().enumerate() {
        for form in ["apply", "carry"] {
            let (_dir, root, sha) = withdrawn(&format!("{form}-t70-{n}"), withdrawn_here);
            let root = &root;
            let plan_md = R70_TASKS.replace("tasks.md", "plan.md");
            let (text, plan) = if form == "apply" {
                let applied = apply(root, &sha, false);
                let verified = matches!(applied, Ok(Applied::Verified { .. }));
                assert!(verified, "{applied:?}");
                let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
                (read(R70_TASKS), read(&plan_md))
            } else {
                let (code, out, err) = super::commit_by_every_rule(root, root, &sha);
                assert_eq!(code, 0, "{out}{err}");
                let show = |p: &str| git(root, &["show", &format!("HEAD:{p}")]);
                (show(R70_TASKS), show(&plan_md))
            };
            let why = format!("{form} withdrawn_here={withdrawn_here}:\n{text}\n{plan}");
            assert_eq!(boxed(&text, "T67"), 1, "{why}");
            has(
                &text,
                "- [x] T67 a task Withdrawn 2026-12-02: covered by r135\n      research: rendering",
            );
            assert_eq!((boxed(&text, "T66"), boxed(&text, "T68")), (1, 1), "{why}");
            assert!(!plan.contains("### T67"), "{why}");
            assert!(plan.contains("### T68 ("), "{why}");
        }
    }
}

// A stop that names no unmerged path, which is an error of the archive rule itself, is said whole after the paths and never dropped.
#[test]
fn a_stop_naming_no_unmerged_path_is_said_after_the_paths() {
    let unmerged = ["a.md".to_owned(), "b.md".to_owned()];
    let stops = [
        "b.md (no rule merges it)".to_owned(),
        "git mv -- x y failed: fatal: conflicted".to_owned(),
    ];
    assert_eq!(
        left(&unmerged, &stops),
        [
            "a.md (its rule would resolve it; left with the rest)",
            "b.md (no rule merges it)",
            "git mv -- x y failed: fatal: conflicted",
        ]
    );
}

// Would catch: a stopped apply that lists as left, or as unresolved, an archive index its rule had already staged.
#[test]
fn a_stopped_apply_lists_only_the_paths_still_unmerged() {
    let (_dir, root, builder) = trees("apply-archive-staged");
    archive_beside_code(&root, &builder);
    let (code, _, err) = applied(&root, &builder);
    assert_eq!(code, 2);
    has(&err, " - the paths left unmerged: rust/lib.rs (");
    assert!(!err.contains("nothing was resolved"), "{err}");
    assert!(!err.contains(ARCHIVE), "{err}");
    assert_eq!(
        git(&root, &["diff", "--name-only", "--diff-filter=U"]),
        "rust/lib.rs"
    );
}
