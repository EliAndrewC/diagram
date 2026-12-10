//! 477 T362: a feature's archive index and note under `staging` by the archive's merge rule - check-2238 and check-2244's promotions
//! stopped on `specs/477-lane-builder-followups/archive/INDEX.md (no rule merges it)`, two ticks on two branches each adding a part.

use std::path::Path;

use l7r_gate_core::ci::fixtures::git;

use super::super::super::branches::DEVELOP;
use super::{on, tiers};

const AT: &str = "specs/451-x/archive";

/// A part's text as a tick writes it: its header line, then its task's box.
fn part(n: usize, id: &str) -> String {
    format!(
        "# 451-x - tasks-done.md, part {n} ({id} to {id}), cut by `make archive-split` (451 T537); what is where: archive/INDEX.md\n\n\
- [x] {id} done\n"
    )
}

/// The index of `parts` (`(name, task)` of tasks-done.md), as the archive writes it.
fn index(parts: &[(&str, &str)]) -> String {
    let names: Vec<&str> = parts.iter().map(|(n, _)| *n).collect();
    let mut tasks = serde_json::Map::new();
    for (name, id) in parts {
        tasks.insert((*id).to_owned(), serde_json::json!([name]));
    }
    let v = serde_json::json!({"parts": {"tasks-done.md": names}, "tasks": {"tasks-done.md": tasks}, "bound": 20000});
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

/// The files of an archive holding `parts`, its note `note`.
fn archive(parts: &[(&str, &str)], note: &str) -> Vec<(String, String)> {
    let mut files = vec![
        (format!("{AT}/index.json"), index(parts)),
        (format!("{AT}/INDEX.md"), note.to_owned()),
    ];
    for (i, (name, id)) in parts.iter().enumerate() {
        files.push((format!("{AT}/{name}"), part(i + 1, id)));
    }
    files
}

fn commit(root: &Path, at: &str, files: &[(String, String)]) -> String {
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    on(root, at, &files)
}

fn show(root: &Path, tree: &str, rel: &str) -> String {
    git(root, &["show", &format!("{tree}:{AT}/{rel}")])
}

/// Both sides adding part 2 (the tick's T8 on `develop`'s tip, `staging`'s T9): the commit's part keeps its name, `staging`'s is
/// renumbered 3, the index holds both and the note is written again from it.
#[test]
fn two_ticks_parts_go_under_staging_by_the_archive_s_merge_rule() {
    let (_d, root) = tiers("fast-track-archive-index");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one = ("tasks-done/001-T2-T2.md", "T2");
    let base = commit(&root, &start, &archive(&[one], "the note, one part\n"));
    let ours = commit(
        &root,
        &base,
        &archive(
            &[one, ("tasks-done/002-T9-T9.md", "T9")],
            "the note, staging's\n",
        ),
    );
    let theirs = commit(
        &root,
        &base,
        &archive(
            &[one, ("tasks-done/002-T8-T8.md", "T8")],
            "the note, the tick's\n",
        ),
    );
    let tree = super::super::spec_files::merged(&root, None, &ours, &theirs)
        .unwrap()
        .unwrap();
    let merged: serde_json::Value =
        serde_json::from_str(&show(&root, &tree, "index.json")).unwrap();
    let three = "tasks-done/003-T9-T9.md";
    assert_eq!(
        merged["parts"]["tasks-done.md"],
        serde_json::json!([one.0, "tasks-done/002-T8-T8.md", three])
    );
    assert_eq!(
        merged["tasks"]["tasks-done.md"]["T9"],
        serde_json::json!([three])
    );
    assert!(show(&root, &tree, three).starts_with("# 451-x - tasks-done.md, part 3 (T9 to T9)"));
    let listed = git(&root, &["ls-tree", "-r", "--name-only", &tree, AT]);
    assert!(!listed.contains("002-T9-T9"), "{listed}");
    let note = show(&root, &tree, "INDEX.md");
    let bytes: usize = [part(1, "T2"), part(2, "T8"), part(3, "T9")]
        .iter()
        .map(String::len)
        .sum();
    let row = format!("| tasks-done.md | 3 | {bytes} | `{}` | `{three}` |", one.0);
    assert!(note.contains(&row), "{note}");
}

/// The note alone conflicting (the index changed on one side): the index kept, the note written again from it.
#[test]
fn a_note_alone_in_conflict_is_written_again_from_the_index() {
    let (_d, root) = tiers("fast-track-archive-note");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one = ("tasks-done/001-T2-T2.md", "T2");
    let two = [one, ("tasks-done/002-T8-T8.md", "T8")];
    let base = commit(&root, &start, &archive(&[one], "the note\n"));
    let ours = commit(&root, &base, &archive(&[one], "the note, staging's\n"));
    let theirs = commit(&root, &base, &archive(&two, "the note, the tick's\n"));
    let tree = super::super::spec_files::merged(&root, None, &ours, &theirs)
        .unwrap()
        .unwrap();
    assert_eq!(show(&root, &tree, "index.json"), index(&two).trim_end());
    let note = show(&root, &tree, "INDEX.md");
    assert!(note.contains("| tasks-done.md | 2 |"), "{note}");
}

/// What the rule leaves is said with the index's path: a task both sides archived, a side lacking the index, an index not JSON.
#[test]
fn an_archive_index_the_rule_cannot_merge_is_said_with_its_path() {
    let (_d, root) = tiers("fast-track-archive-left");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one = ("tasks-done/001-T2-T2.md", "T2");
    let base = commit(&root, &start, &archive(&[one], "the note\n"));
    let merged = |a: &str, b: &str| {
        super::super::spec_files::merged(&root, None, a, b)
            .unwrap()
            .unwrap_err()
    };
    // T8 ticked on both sides, into parts of two names
    let ours = commit(
        &root,
        &base,
        &archive(&[one, ("tasks-done/002-T8-T9.md", "T8")], "staging's\n"),
    );
    let theirs = commit(
        &root,
        &base,
        &archive(&[one, ("tasks-done/002-T8-T8.md", "T8")], "the tick's\n"),
    );
    assert_eq!(
        merged(&ours, &theirs),
        format!("{AT}/index.json (a task archived on both sides: T8)")
    );
    // the index not JSON on one side
    let bad = commit(
        &root,
        &base,
        &[(format!("{AT}/index.json"), "{ not json\n".to_owned())],
    );
    let why = merged(&bad, &theirs);
    assert!(
        why.starts_with(&format!("{AT}/index.json (stage 2 is not JSON: ")),
        "{why}"
    );
    // the index removed on one side
    git(&root, &["checkout", "-q", "--detach", &base]);
    git(&root, &["rm", "-q", &format!("{AT}/index.json")]);
    git(&root, &["commit", "-qm", "gone"]);
    let gone = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        merged(&gone, &theirs),
        format!("{AT}/index.json (a side lacks it)")
    );
}
