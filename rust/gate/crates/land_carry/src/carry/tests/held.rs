// A carried file whose change HEAD already holds. The builder appended rows to the review ledger that reached the clone by another
// route, among others. The union driver then merges the pick to HEAD's own text, so the carry moves nothing there, and HEAD's blob is
// not the commit's.

use std::cell::Cell;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::rc::Rc;

use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::apply::{apply, verified, Applied};
use super::super::{change_held, holds_change, missing, Form};
use super::{carried, commit, git};
use crate::held::repo;

const LEDGER: &str = ".tooling/logs/review-ledger/2026-11.md";

// A clone whose ledger holds rows a and b under the union driver; a builder's commit that adds x, y and `rust/held.rs`; and the clone
// then given x and y with w after them. Returns the clone, the builder and the builder's sha.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, String) {
    let (dir, root) = repo(tag);
    commit(
        &root,
        "the ledger",
        &[
            (
                ".gitattributes",
                ".tooling/logs/review-ledger/*.md merge=union\n",
            ),
            (LEDGER, "| a |\n| b |\n"),
        ],
    );
    let builder = dir.join("builder");
    let path = builder.to_string_lossy().into_owned();
    git(&root, &["worktree", "add", "-q", "-b", "builder", &path]);
    commit(
        &builder,
        "T73: code",
        &[
            ("rust/held.rs", "fn held() {}\n"),
            (LEDGER, "| a |\n| b |\n| x |\n| y |\n"),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    commit(
        &root,
        "its rows by another route",
        &[(LEDGER, "| a |\n| b |\n| x |\n| y |\n| w |\n")],
    );
    (dir, root, builder, sha)
}

#[test]
fn a_carry_whose_ledger_rows_head_already_holds_among_others_is_verified() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let (_dir, root, builder, _) = world("carry-held-rows");
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""));
    has(&out, "its 2 non-spec file(s) in HEAD");
    assert_eq!(
        std::fs::read_to_string(root.join(LEDGER)).unwrap(),
        "| a |\n| b |\n| x |\n| y |\n| w |\n"
    );
}

#[test]
fn a_file_whose_change_head_holds_is_held_and_one_head_lacks_still_is_not() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let (_dir, root, _builder, sha) = world("carry-held-missing");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let lacks = Ok((2, vec!["rust/held.rs".to_owned()]));
    assert_eq!(missing(&root, &sha, &head, &[], Form::Commit), lacks);
    // the no-commit form reads the working tree, where the same file is held and the same one is lacking
    assert_eq!(missing(&root, &sha, &head, &[], Form::NoCommit), lacks);
    // HEAD's rows taken out again: the ledger no longer held
    commit(&root, "rows gone", &[(LEDGER, "| a |\n| b |\n| w |\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let both = vec![
        ".tooling/logs/review-ledger/2026-11.md".to_owned(),
        "rust/held.rs".to_owned(),
    ];
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit),
        Ok((2, both))
    );
}

#[test]
fn a_change_is_held_by_its_lines_counted_never_by_a_reorder_or_a_common_line_alone() {
    let parent = "a\n}\nb\n";
    // the added rows are held among others, and the removed line is gone
    assert!(holds_change(parent, "a\n}\nb\nx\n", "a\n}\nw\nb\nx\nv\n"));
    assert!(holds_change(parent, "a\n}\n", "a\n}\nw\n"));
    // an added row is missing, or a removed line is still there
    assert!(!holds_change(parent, "a\n}\nb\nx\n", "a\n}\nb\nw\n"));
    assert!(!holds_change(parent, "a\n}\n", "a\n}\nb\nw\n"));
    // where a line that also stands elsewhere is added, HEAD must have as many of it as the commit's file
    assert!(!holds_change(parent, "a\n}\nb\n}\n", "a\n}\nb\nw\n"));
    assert!(holds_change(parent, "a\n}\nb\n}\n", "}\na\n}\nb\n"));
    // a reorder changes no count, so no count can show that it is held
    assert!(!holds_change(parent, "b\n}\na\n", parent));
}

// A root commit has no `sha^`, so no predecessor of its state is looked for: a file that HEAD holds otherwise than the root commit
// left it is not held.
#[test]
fn a_root_commit_s_file_head_rewrote_is_not_held_and_no_predecessor_is_asked() {
    let (_dir, root) = repo("carry-held-root");
    let base = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "rewritten", &[("rust/lib.rs", "fn b() {}\n")]);
    assert_eq!(
        change_held(&root, &base, "rust/lib.rs", Form::Commit),
        Ok(false)
    );
}

// A modify/delete conflict resolved as the base's deletion: the builder edits `rust/lib.rs`, the base deletes it, the no-commit apply
// stops on it unmerged, and the builder resolves it with `git rm`. The deletion that the resolution kept is held. A file that the
// commit edits and the base still holds, dropped from the working tree, is not.
#[test]
fn a_file_the_base_deleted_and_the_resolution_kept_deleted_is_held() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let (_dir, root, builder) = super::trees("held-base-deleted");
    commit(
        &builder,
        "T65: code",
        &[
            ("rust/lib.rs", "fn builder() {}\n"),
            ("rust/held.rs", "fn held() {}\n"),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    git(&root, &["rm", "-q", "--", "rust/lib.rs"]);
    git(&root, &["commit", "-qm", "the base retires it"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(_))
    ));
    git(&root, &["rm", "-q", "--", "rust/lib.rs"]);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(2)));
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit).map(|m| m.1),
        Ok(vec!["rust/held.rs".to_owned()])
    );
    // the commit's new file is dropped as well: the base never held it, so its absence is no deletion that was kept
    git(&root, &["rm", "-q", "--cached", "--", "rust/held.rs"]);
    std::fs::remove_file(root.join("rust/held.rs")).unwrap();
    assert_eq!(
        verified(&root, &sha, &[]),
        Ok(Err(vec![
            "the working tree does not hold the applied commit's rust/held.rs".to_owned()
        ]))
    );
}

// A deletion that the base never made. The builder starts from a tree that holds `rust/staged.rs`, which the landing tree has not
// received, and edits it. The apply stops on a modify/delete conflict, and a `git rm` by hand drops the edit. The merge base of
// `before` and the commit lacks the file, so its absence is no deletion that was kept, and the file is not held.
#[test]
fn a_deletion_the_base_never_made_is_not_held() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let (_dir, root, builder) = super::trees("held-never-based");
    commit(
        &builder,
        "staging's file",
        &[("rust/staged.rs", "fn staged() {}\n")],
    );
    commit(
        &builder,
        "T70: code",
        &[("rust/staged.rs", "fn staged() { builder() }\n")],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(_))
    ));
    git(&root, &["rm", "-q", "--", "rust/staged.rs"]);
    assert_eq!(
        verified(&root, &sha, &[]),
        Ok(Err(vec![
            "the working tree does not hold the applied commit's rust/staged.rs".to_owned()
        ]))
    );
}

// The file that the work moves in the cases below, at the base's path and at the work's.
const OLD: &str = "rust/shared/src/policy/bundle.rs";
const NEW: &str = "rust/shared/queue/src/policy/bundle.rs";

// The module's text, with its crate and its directory the base's or the work's. Most of it is the same in both, so that git reads the
// move as one.
fn module(krate: &str, dir: &str) -> String {
    let rest: String = (0..20).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "// What stands, line {n}.");
        folded
    });
    format!("{rest}// The bundle is at most [`{krate}::brief::JOBS_MAX`] tasks.\nuse std::path::Path;\n\npub fn touches(line: &str) -> bool {{\n    {krate}::brief::mechanism(line)\n}}\n\npub fn file() -> &'static Path {{\n    Path::new(\"{dir}/src/policy.rs\")\n}}\n")
}

// The base holds [`OLD`], the builder's commit moves it to [`NEW`] as `text`, and where `retired` the base then deletes it at the old
// path. The work is applied onto the base and its copy dropped from the tree. Returns the tree and the commit.
fn moved_away(tag: &str, text: &str, retired: bool) -> (TempDir, PathBuf, String) {
    let (dir, root, builder) = super::trees(tag);
    let was = module("crate", "rust/shared");
    commit(&root, "the module", &[(OLD, &was)]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&builder, &["merge", "-q", "--ff-only", &tip]);
    git(&builder, &["rm", "-q", "--", OLD]);
    commit(&builder, "T40: the split", &[(NEW, text)]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    if retired {
        git(&root, &["rm", "-q", "--", OLD]);
        git(&root, &["commit", "-qm", "the base retires it"]);
    }
    let applied = apply(&root, &sha, false);
    assert_eq!(matches!(applied, Ok(Applied::Conflict(_))), retired);
    git(&root, &["rm", "-q", "-f", "--", NEW]);
    (dir, root, sha)
}

// What the end of the no-commit form says where the work's copy at [`NEW`] was dropped and is not held.
fn dropped() -> Result<usize, Vec<String>> {
    Err(vec![format!(
        "the working tree does not hold the applied commit's {NEW}"
    )])
}

// The work moves a file, changing only the paths in it, while the base deletes it at its old path, and the resolution keeps the
// deletion. The deletion is found at the path that the work moved the file from, so the file is held and not read as dropped.
#[test]
fn a_file_the_work_moved_and_the_base_deleted_is_held() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let text = module("karo_lane", "rust/shared/queue");
    let (_dir, root, sha) = moved_away("held-moved-deleted", &text, true);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(2)));
}

// Where the work also changed the moved file beyond its paths, that change is lost with the deletion: refused, and named.
#[test]
fn a_moved_file_the_work_also_changed_is_not_held_by_the_base_s_deletion() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let text = module("karo_lane", "rust/shared/queue").replace("(line)\n", "(line) || true\n");
    let (_dir, root, sha) = moved_away("held-moved-changed", &text, true);
    assert_eq!(verified(&root, &sha, &[]), Ok(dropped()));
}

// Where the base still holds the moved file at its old path there is no deletion to keep, so the file is not held.
#[test]
fn a_moved_file_the_base_still_holds_dropped_from_the_tree_is_not_held() {
    let text = module("karo_lane", "rust/shared/queue");
    let (_dir, root, sha) = moved_away("held-moved-standing", &text, false);
    assert_eq!(verified(&root, &sha, &[]), Ok(dropped()));
}

// The git commands the end's check asks of a commit of `files` files and one more: HEAD holds the files already, by another commit, and
// lacks the one more. `ruled`: a rule resolved them all.
fn asked_for(tag: &str, files: usize, form: Form, ruled: bool) -> usize {
    let (dir, root) = repo(tag);
    let builder = dir.join("builder");
    let path = builder.to_string_lossy().into_owned();
    git(&root, &["worktree", "add", "-q", "-b", "builder", &path]);
    let names: Vec<String> = (0..files).map(|n| format!("docs/{n:02}.md")).collect();
    let every: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), n.as_str())).collect();
    let more = [("docs/05-lost.md", "lost\n")];
    commit(&builder, "T1: many", &[&every[..], &more].concat());
    commit(&root, "the same by another route", &every);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let mut kept = vec!["docs/05-lost.md (a rule)".to_owned()];
    kept.extend(names.iter().map(|n| format!("{n} (a rule)")));
    let (kept, lost) = if ruled {
        (kept, vec![])
    } else {
        (vec![], vec!["docs/05-lost.md".to_owned()])
    };
    // every start is counted and none answered here
    let started = Rc::new(Cell::new(0));
    let count = Rc::clone(&started);
    let before = karo_os::spawn::answering(Some(Rc::new(move |_, _| {
        count.set(count.get() + 1);
        None
    })));
    let said = missing(&root, &sha, "HEAD", &kept, form);
    karo_os::spawn::answering(before);
    assert_eq!(said, Ok((files + 1, lost)));
    started.get()
}

// A hand-in of 4,113 files started a git for each, 43 s of it (S1605). Would catch a question asked of each file again, and an answer
// given to the file beside its own: the one file lost is named out of the middle of the list.
#[test]
fn the_end_asks_git_as_often_of_many_files_as_of_few() {
    for (form, tag) in [(Form::Commit, "commit"), (Form::NoCommit, "work")] {
        let few = asked_for(&format!("carry-few-{tag}"), 3, form, false);
        let many = asked_for(&format!("carry-many-{tag}"), 40, form, false);
        assert_eq!(few, many);
        // files a rule resolved are asked nothing: the commit's own names and the one diff alone
        let ruled = asked_for(&format!("carry-ruled-{tag}"), 40, form, true);
        assert!(ruled < few, "{ruled} of {few}");
    }
}
