// The taking of main on the real git: where a hook of the clone's acts, since the repository in memory runs none, and where an ident's
// `refs.json` is written again, since that asks `git grep` of a process of its own.

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_land_base::testkit::{hook, repo};

use super::super::{take_main, Took};
use super::untested::{json, world_in, JSON, REFS};
use super::{with_line, World, NOW, TASKS_MD};

#[test]
fn a_resolved_merge_whose_commit_git_refuses_is_aborted_and_filed() {
    let w = World::of(repo("take-main-commit-refused"), &[]);
    let old = w.on_staging(&[(TASKS_MD, &with_line("T7"))]);
    let main = w.on_main(&[(TASKS_MD, &with_line("T8"))]);
    hook(
        &w.root,
        "pre-commit",
        "no-commit",
        "echo refused by the hook >&2; exit 1",
    );
    std::fs::write(w.common().join("no-commit"), "").unwrap();
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files: vec!["the merge's commit failed: refused by the hook".to_owned()],
            repair: "r1".to_owned()
        })
    );
    assert_eq!((w.staging(), w.head()), (old.clone(), old));
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
}

#[test]
fn a_merge_whose_end_does_not_verify_moves_nothing() {
    // a hook that edits a tracked file once the merge is made: the tree is not clean after the merge's commit
    let w = World::of(repo("take-main-not-verified"), &[]);
    let old = w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    let main = w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    hook(
        &w.root,
        "post-merge",
        "dirty",
        "echo edited >> rust/staged.rs",
    );
    std::fs::write(w.common().join("dirty"), "").unwrap();
    let why = take_main(&w.tree, NOW).unwrap_err();
    let opens = format!(
        "NOT VERIFIED - origin/main {} into staging {}, staging not moved: ",
        &main[..10],
        &old[..10]
    );
    let dirty = why.contains("the tree holds staged or changed files");
    assert!(why.starts_with(&opens) && dirty, "{why}");
    assert_eq!(w.staging(), old);
}

#[test]
fn the_rest_of_the_file_is_merged_as_text_and_a_refs_json_git_merged_is_written_again() {
    // neither side touched refs.json: it lists what ident.json names, so the merged list's paths are written into it
    let w = world_in(repo("take-main-untested-rest"), &json("s", &["docs/a.md"]));
    w.on_staging(&[(JSON, &json("s", &["docs/b.md"])), ("docs/b.md", "b\n")]);
    w.on_main(&[
        (JSON, &json("new", &["docs/a.md", "docs/c.md"])),
        ("docs/c.md", "c\n"),
    ]);
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Merged { .. }), "{took:?}");
    assert_eq!(w.text(JSON), json("new", &["docs/b.md", "docs/c.md"]));
    let refs = w.text(REFS);
    assert!(
        refs.contains("docs/b.md") && refs.contains("docs/c.md"),
        "{refs}"
    );
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
}
