// The carry's no-commit form (461 T05, plan D3): a commit applied onto HEAD with the carry's rules and left uncommitted, ending
// verified on its own end - nothing in progress, nothing unmerged, the commit's non-spec files in the working tree - where the carry's
// own end asks "nothing staged", which a no-commit apply contradicts by design.

use std::fmt::Write as _;
use std::path::Path;

use super::super::super::tests::has;
use super::super::super::unfinished::asked;
use super::super::apply::{apply, left, verified, Applied};
use super::super::Form;
use super::{cli, commit, git, record, trees, with_line, REVIEW, TASKS_MD};

// The no-commit apply of `from`'s HEAD onto `root` through the command line: its exit, stdout and stderr.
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
    // RED FIRST (461 T05): with the carry's own end (every refusal, "nothing staged" among them) this apply is NotVerified on
    // `rust/held.rs` standing staged - the contradiction D3 names; 5 of the form's 8 tests red so, 2026-11-27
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
        "A  rust/held.rs\nM  specs/451-x/tasks.md"
    );
    // nothing stands to continue or skip: a -n pick writes no marker
    assert!(!root.join(".git/CHERRY_PICK_HEAD").exists());
    let sha = head(&builder);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(1)));
}

#[test]
fn a_commit_the_clone_holds_is_applied_by_its_sha_alone_and_its_done_ref_kept() {
    // the command's door for a caller below the land crate (461 T09's handout in the task crate, which cannot call `apply` in
    // process): `land --carry --no-commit "" <sha>`, the commit a done ref keeps, never spent here - the successor's hand-in
    // supersedes it (D14)
    let (_dir, root, builder) = trees("apply-sha");
    commit(&builder, "T05: code", &[("rust/held.rs", "fn held() {}\n")]);
    let sha = head(&builder);
    let kept = "refs/l7r/done/451-T05";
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
    // the base already lacks the file the commit deletes: the pick leaves it unchanged against HEAD, so it is held by its content -
    // absent in the working tree as in the commit, `rev-parse -q --verify <sha>:<path>` answering `(1, "")` as the form's own reading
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
    // every change already in HEAD: a -n pick exits 0, stages nothing and leaves nothing standing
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
    // the shape of the carry's own test: each side's Occasions line after the same line, and each side's verdict in the record
    let (_dir, root, builder) = trees("apply-rules");
    commit(
        &builder,
        "T05: code",
        &[
            ("rust/detect.rs", "fn detect() {}\n"),
            (TASKS_MD, &with_line("T05")),
            (REVIEW, &record(Some("T05"))),
        ],
    );
    commit(
        &root,
        "T06 here first",
        &[
            (TASKS_MD, &with_line("T06")),
            (REVIEW, &record(Some("T06"))),
        ],
    );
    let (code, out, err) = applied(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "in the working tree; resolved specs/451-x/plan-review.json (the record's merge), specs/451-x/tasks.md (both sides' list lines)\n");
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "A  rust/detect.rs\nM  specs/451-x/plan-review.json\nM  specs/451-x/tasks.md"
    );
    assert_eq!(git(&root, &["log", "-1", "--format=%s"]), "T06 here first");
}

// A tasks.md of the open boxes named, each with its research line unless listed in `bare`.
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
    // RED FIRST (461 T05, 2026-11-27): while `resolve_all` read the applied side as `CHERRY_PICK_HEAD`, which a -n pick never writes,
    // `git show CHERRY_PICK_HEAD:<path>` failed and its error text was handed in as a side, so T2 stayed bare. The shape of the
    // carry's own test of it: the plan conflicts (resolved by section), the tasks merge cleanly, the clone's T2 bare
    let plan = "specs/451-x/plan.md";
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
    has(&out, "; resolved specs/451-x/plan.md (by section), specs/451-x/tasks.md (a bare box's lines restored)\n");
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert_eq!(tasks, boxes(&["3", "1", "2", "9", "4"], &[]));
}

#[test]
fn a_tasks_md_of_an_apply_git_merged_wholly_cleanly_takes_its_boxes_lines_from_the_applied_commit()
{
    // RED FIRST (468 T05, 2026-12-01): with no conflict at all, `resolve_all` never ran, so the clone's bare T2 stayed bare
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
        "; resolved specs/451-x/tasks.md (a bare box's lines restored)\n",
    );
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert_eq!(tasks, boxes(&["3", "1", "2", "9", "4"], &[]));
}

#[test]
fn a_code_conflict_is_left_in_the_tree_named_and_verified_once_resolved_by_hand() {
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
    // RED FIRST (461 T05, the advisor's reading, 2026-11-27): the refusal named only rust/lib.rs, the one path no rule resolves,
    // though the rules' all-or-none leaves tasks.md unmerged too
    has(&err, " uncommitted, with a conflict this command does not resolve - nothing was resolved, every path left unmerged: rust/lib.rs (a line that is not prose: `fn a() {}`), specs/451-x/tasks.md (its rule would resolve it; left with the rest) - resolve each, `git -C ");
    has(
        &err,
        "add -- <path>`, and nothing to continue or commit (the no-commit form's caller commits)\n",
    );
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "A  rust/held.rs\nUU rust/lib.rs\nUU specs/451-x/tasks.md"
    );
    // the resumed hand-in's question: unmerged - in this form's words, never "commit" - then resolved by hand to the clone's own
    // text (the builder's change dropped), then to the builder's
    let unmerged = verified(&root, &sha, &[]).unwrap().unwrap_err();
    assert_eq!(unmerged.len(), 1);
    has(&unmerged[0], "2 path(s) unmerged in ");
    has(
        &unmerged[0],
        " (rust/lib.rs specs/451-x/tasks.md) - resolve each and `git -C ",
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
    let (_dir, root, builder) = trees("apply-refused");
    commit(
        &builder,
        "T05: code",
        &[("rust/lib.rs", "fn builder() {}\n")],
    );
    let sha = head(&builder);
    // what the apply came to, as its Debug words: each is a refusal
    let refused = |r: Result<Applied, String>| {
        let said = format!("{r:?}");
        assert!(said.starts_with("Ok(Refused("), "{said}");
        said
    };
    has(
        &refused(apply(&root, "no-such-ref", false)),
        " holds no commit no-such-ref",
    );
    // an unstaged edit in the pick's way: git refuses to start, nothing unmerged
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
    // an end that does not verify is NotVerified: no apply in a scratch repository reaches it (a -n pick that exits 0 leaves its
    // files in the working tree), so the end's answer is handed in
    // and keeps the rules' resolved list (461 T39): the resume asks the end again with it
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
    has(&said.err, " uncommitted:\n  a reason\n");
    // the hand step a no-commit pick names after its page is regenerated by hand
    assert_eq!(
        Form::NoCommit.then(),
        "nothing to continue (the no-commit form commits nothing)"
    );
}

#[test]
fn a_stacked_apply_lays_a_second_commit_over_the_first_s_staged_paths() {
    // RED FIRST (461 T96): a repair of several changes, or a bundle whose tasks each have a done commit, is handed out by one
    // no-commit apply a commit, each onto the last's staged paths - and the apply refused the second for them ("13 staged path(s)
    // stand uncommitted", `make builder-brief REPAIR=r3`, 2026-11-28); `--stacked` lays it over them, as `git cherry-pick -n` does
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
    // without the flag the second is refused for the first's staged path, nothing applied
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
    // a pick in progress or a path unmerged is refused stacked as plain: only the staged paths are the stack's
    std::fs::write(root.join(".git/CHERRY_PICK_HEAD"), format!("{two}\n")).unwrap();
    let held = cli(&words(&["--no-commit", "--stacked", "", &two]), &root);
    assert_eq!(held.code, 2);
    has(&held.stderr, "a cherry-pick is in progress in ");
    // the flag is the no-commit form's alone
    let alone = cli(&words(&["--stacked", "", &two]), &root);
    assert_eq!(alone.code, 2);
    has(
        &alone.stderr,
        "usage: l7r-gate land --carry [--no-commit [--stacked]]",
    );
}

// The `diff` commands among `asked` that pass over the whole tree - no pathspec after `--` - each its arguments joined.
fn tree_wide(asked: &[Vec<String>]) -> Vec<String> {
    asked
        .iter()
        .filter(|a| a.iter().any(|w| w == "diff") && !a.iter().any(|w| w == "--"))
        .map(|a| a.join(" "))
        .collect()
}

#[test]
fn the_apply_asks_git_one_tree_wide_question_before_the_pick_and_one_after() {
    // RED FIRST (462 T594): the verified end asked four (`diff --diff-filter=U` twice, `diff --cached`, `diff HEAD`), three of
    // them a stat of every tracked file, and the refusals before the pick two more - 6 on a clean apply; measured on 462 T591's
    // replay, 155, 154, 143 and 58 ms in the clone's 31,652-file tree. Now the index alone is asked, once each side of the pick,
    // and the applied files' change against HEAD is asked of those files alone.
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
    // the applied files' own question, by pathspec
    has(
        &every
            .iter()
            .map(|a| a.join(" "))
            .collect::<Vec<_>>()
            .join("\n"),
        "--literal-pathspecs diff --name-only --no-renames HEAD -- rust/held.rs",
    );
}

// 464 T134's three sides of `specs/464-develop-to-main-tier/tasks.md`, from the r70 repair: the ejected change's parent
// (dacd5fecab), the ejected change bc9b5655b5 filing T126, and develop's tip the repair re-applied it onto (c71fd11b3c), whose
// T126 the eject's revert kept (it keeps `specs/`).
const R70: [&str; 3] = [
    include_str!("../fixtures/t134-tasks/tasks.md.parent"),
    include_str!("../fixtures/t134-tasks/tasks.md.commit"),
    include_str!("../fixtures/t134-tasks/tasks.md.base"),
];
const R70_TASKS: &str = "specs/464-develop-to-main-tier/tasks.md";

// The box lines of `text` that open with `- [ ] <id> ` or `- [x] <id> `.
fn boxed(text: &str, id: &str) -> usize {
    text.lines()
        .filter(|l| {
            [" ", "x", "X"]
                .iter()
                .any(|b| l.starts_with(&format!("- [{b}] {id} ")))
        })
        .count()
}

// A clone at `parent`'s tasks.md, a builder's commit of `commit`'s over it, and the clone moved on to `base`'s: the builder's
// commit's sha.
fn re_applied(
    tag: &str,
    [parent, commit_text, base]: [&str; 3],
) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf, String) {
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
    // RED FIRST (464 T134): the r70 repair's re-apply of bc9b5655b5 onto c71fd11b3c - a clean text merge - added T126's box a
    // second time after T128 while the first stood (develop's snapshot 8ec3d29d88, lines 26 and 30)
    let (_dir, root, sha) = re_applied("apply-r70", R70);
    let root = &root;
    assert_eq!(boxed(R70[2], "T126"), 1);
    let applied = apply(root, &sha, false);
    let Ok(Applied::Verified { files: 1, resolved }) = applied else {
        panic!("{applied:?}")
    };
    let text = std::fs::read_to_string(root.join(R70_TASKS)).unwrap();
    assert_eq!(boxed(&text, "T126"), 1, "{text}");
    // the box's research line went with it: the file is the base's whole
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
    // a box the change TICKS is no second line of it, and a box under an id the base holds with other words is another task -
    // spec-lint's duplicate-id check names it (464 T131), the apply drops no one's task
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
    // RED FIRST (464 T137): `make carry`'s clean pick committed at once, so T134's drop ran in the no-commit form alone - the r70
    // re-apply carried by the commit form left T126's box twice in the commit it made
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
    // one commit, the builder's: its author and subject kept, nothing left staged or standing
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

// 468 T12's sides of `specs/462-efficiency-backlog/`, from the r105 repair: the ejected change 88a5e4aff0 filed T641's box after
// T647 in tasks.md; a landing then ticked T641 and `make tick` moved it to tasks-done.md, so the base 95972648e6 was re-applied
// onto holds it in the archive alone. The box's words are T641's own, abridged.
const R105_TASKS: &str = "specs/462-efficiency-backlog/tasks.md";
const R105_DONE: &str = "specs/462-efficiency-backlog/tasks-done.md";
const R105_T641: &str = "T641 [bugfix] flaky lane test runner::tests::a_staged_hand_in_starts_the_correctness_tier_s_runner_and_nothing_else_does (rust/gate/crates/lane/src/runner/tests.rs:553): red 1 of 16 whole-crate runs";

// A clone at the parent's tasks.md, a builder's commit filing T641 over it, and the clone moved on to T641 ticked and archived:
// the builder's commit's sha.
fn r105(tag: &str) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf, String) {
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
    // RED FIRST (468 T12): taken::again read HEAD's tasks.md alone, so T641 - ticked and in tasks-done.md - was not held and the
    // re-apply's box stood: 95972648e6 revived it open, and the correctness tier refused every snapshot 'task id T641 is on two
    // task lines' until 462 T648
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
    // the commit form alike
    let (_dir, root, sha) = r105("carry-r105");
    let said = cli(&[String::new(), sha], &root);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let text = git(&root, &["show", &format!("HEAD:{R105_TASKS}")]);
    assert_eq!(boxed(&text, "T641"), 0, "{text}");
}

// 468 T70's sides, from 470 T35's hand-in (2026-12-02): the builder's tree stood at develop, before 468 T67 was filed, and built on
// 468 T66's diff applied uncommitted, so its commit FILES T67's open box and plan stub; staging meanwhile withdrew T67 (its box
// ticked `Withdrawn ...`, its stub removed) and filed T68. `withdrawn_here` says which side holds the withdrawal: staging's (the
// case seen), or the applied commit's (the other way round, staging's T67 open). The builder's commit's sha.
fn withdrawn(
    tag: &str,
    withdrawn_here: bool,
) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf, String) {
    use l7r_gate_plan::plan::template::stubs;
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
    // RED FIRST (468 T70): 470 T35's hand-in re-added 468 T67's open box and its plan stub beside staging's withdrawal - the
    // withdrawn box's words are the open one's with ` Withdrawn ...` appended, so taken::again read them as another task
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
                let said = cli(&[String::new(), sha.clone()], root);
                assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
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

// 477 T717: a stop that names no unmerged path - the archive rule's own error - is said whole after the paths, never dropped.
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
