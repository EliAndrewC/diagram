// A feature's archive index and note under `staging` by the archive's merge rule. Without it a promotion stops on `archive/INDEX.md`
// whenever two ticks on two branches have each added a part.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::{DEVELOP, STAGING};
use super::{on, tiers};

const AT: &str = "specs/open/features/451-x/archive";

// A part's text as a tick writes it: its header line, then a box for each of `ids`, worded `by` its branch.
fn worded(n: usize, ids: &[&str], by: &str) -> String {
    let (first, last) = (ids[0], ids[ids.len() - 1]);
    let boxes = ids.iter().fold(String::new(), |mut out, id| {
        let _ = writeln!(out, "- [x] {id} done{by}");
        out
    });
    format!(
        "# 451-x - tasks-done.md, part {n} ({first} to {last}), cut by `make archive-split` (451 T537); what is where: archive/INDEX.md\n\n{boxes}"
    )
}

// A part's text holding `id` alone.
fn part(n: usize, id: &str) -> String {
    worded(n, &[id], "")
}

// The index of `parts` (`(name, tasks)` of tasks-done.md), as the archive writes it.
fn held(parts: &[(&str, &[&str])]) -> String {
    let names: Vec<&str> = parts.iter().map(|(n, _)| *n).collect();
    let mut tasks = serde_json::Map::new();
    for (name, ids) in parts {
        for id in *ids {
            tasks.insert((*id).to_owned(), serde_json::json!([name]));
        }
    }
    let v = serde_json::json!({"parts": {"tasks-done.md": names}, "tasks": {"tasks-done.md": tasks}, "bound": 20000});
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

// The index of `parts` (`(name, task)` of tasks-done.md).
fn index(parts: &[(&str, &str)]) -> String {
    let parts: Vec<(&str, &[&str])> = parts
        .iter()
        .map(|(n, id)| (*n, std::slice::from_ref(id)))
        .collect();
    held(&parts)
}

// The files of an archive holding `parts` (`(name, tasks)`), its note `note`, the boxes of its parts after the first (the base's)
// worded `by` a branch.
fn holding(parts: &[(&str, &[&str])], note: &str, by: &str) -> Vec<(String, String)> {
    let mut files = vec![
        (format!("{AT}/index.json"), held(parts)),
        (format!("{AT}/INDEX.md"), note.to_owned()),
    ];
    for (i, (name, ids)) in parts.iter().enumerate() {
        let by = if i == 0 { "" } else { by };
        files.push((format!("{AT}/{name}"), worded(i + 1, ids, by)));
    }
    files
}

// The files of an archive holding `parts` (`(name, task)`), its note `note`.
fn archive(parts: &[(&str, &str)], note: &str) -> Vec<(String, String)> {
    let parts: Vec<(&str, &[&str])> = parts
        .iter()
        .map(|(n, id)| (*n, std::slice::from_ref(id)))
        .collect();
    holding(&parts, note, "")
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

// Both sides adding part 2 (the tick's T8 on `develop`'s tip, `staging`'s T9): the commit's part keeps its name, `staging`'s is
// renumbered 3, the index holds both and the note is written again from it.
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
    let tree = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    let merged: serde_json::Value =
        serde_json::from_str(&show(&root, &tree, "index.json")).unwrap();
    let third = "tasks-done/003-T9-T9.md";
    assert_eq!(
        merged["parts"]["tasks-done.md"],
        serde_json::json!([one.0, "tasks-done/002-T8-T8.md", third])
    );
    assert_eq!(
        merged["tasks"]["tasks-done.md"]["T9"],
        serde_json::json!([third])
    );
    assert!(show(&root, &tree, third).starts_with("# 451-x - tasks-done.md, part 3 (T9 to T9)"));
    let listed = git(&root, &["ls-tree", "-r", "--name-only", &tree, AT]);
    assert!(!listed.contains("002-T9-T9"), "{listed}");
    let note = show(&root, &tree, "INDEX.md");
    let bytes: usize = [part(1, "T2"), part(2, "T8"), part(3, "T9")]
        .iter()
        .map(String::len)
        .sum();
    let row = format!("| tasks-done.md | 3 | {bytes} | `{}` | `{third}` |", one.0);
    assert!(note.contains(&row), "{note}");
}

// The note alone conflicting (the index changed on one side): the index kept, the note written again from it.
#[test]
fn a_note_alone_in_conflict_is_written_again_from_the_index() {
    let (_d, root) = tiers("fast-track-archive-note");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one = ("tasks-done/001-T2-T2.md", "T2");
    let two = [one, ("tasks-done/002-T8-T8.md", "T8")];
    let base = commit(&root, &start, &archive(&[one], "the note\n"));
    let ours = commit(&root, &base, &archive(&[one], "the note, staging's\n"));
    let theirs = commit(&root, &base, &archive(&two, "the note, the tick's\n"));
    let tree = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    assert_eq!(show(&root, &tree, "index.json"), index(&two).trim_end());
    let note = show(&root, &tree, "INDEX.md");
    assert!(note.contains("| tasks-done.md | 2 |"), "{note}");
}

// The two sides' archives over the base `[one]` merged: the root, the merged tree and the merged index.
fn both(
    tag: &str,
    ours: &[(&str, &[&str])],
    theirs: &[(&str, &[&str])],
) -> (
    karo_os::tempdir::TempDir,
    std::path::PathBuf,
    String,
    serde_json::Value,
) {
    let (d, root) = tiers(tag);
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one: (&str, &[&str]) = ("tasks-done/001-T2-T2.md", &["T2"]);
    let base = commit(&root, &start, &holding(&[one], "the note\n", ""));
    let side = |parts: &[(&str, &[&str])], by: &str| {
        let mut all = vec![one];
        all.extend_from_slice(parts);
        commit(&root, &base, &holding(&all, &format!("the note{by}\n"), by))
    };
    let (ours, theirs) = (side(ours, " on staging"), side(theirs, " on the tick"));
    let tree = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    let index = serde_json::from_str(&show(&root, &tree, "index.json")).unwrap();
    (d, root, tree, index)
}

// The names of the tree's parts of tasks-done.md.
fn parts_in(root: &Path, tree: &str) -> Vec<String> {
    let listed = git(
        root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            tree,
            &format!("{AT}/tasks-done"),
        ],
    );
    listed
        .lines()
        .map(|l| l.rsplit('/').next().unwrap().to_owned())
        .collect()
}

// T8 ticked on both sides into parts of two names: `staging`'s part, holding T8 alone, is removed and the tick's kept.
#[test]
fn a_task_archived_on_both_sides_keeps_the_tick_s_part_alone() {
    let (_d, root, tree, index) = both(
        "fast-track-archive-fold",
        &[("tasks-done/002-T8-T9.md", &["T8"])],
        &[("tasks-done/002-T8-T8.md", &["T8"])],
    );
    assert_eq!(parts_in(&root, &tree), ["001-T2-T2.md", "002-T8-T8.md"]);
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T8"],
        serde_json::json!(["tasks-done/002-T8-T8.md"])
    );
    let note = show(&root, &tree, "INDEX.md");
    assert!(note.contains("| tasks-done.md | 2 |"), "{note}");
}

// `staging`'s part holds T8, which the tick archived too, and T9: T9 stays in it, renumbered 3, T8's box cut from it.
#[test]
fn a_part_holding_a_twice_archived_task_and_another_keeps_the_other_renumbered() {
    let (_d, root, tree, index) = both(
        "fast-track-archive-fold-cut",
        &[("tasks-done/002-T8-T9.md", &["T8", "T9"])],
        &[("tasks-done/002-T8-T8.md", &["T8"])],
    );
    let third = "tasks-done/003-T8-T9.md";
    assert_eq!(
        parts_in(&root, &tree),
        ["001-T2-T2.md", "002-T8-T8.md", "003-T8-T9.md"]
    );
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T9"],
        serde_json::json!([third])
    );
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T8"],
        serde_json::json!(["tasks-done/002-T8-T8.md"])
    );
    let moved = show(&root, &tree, third);
    assert!(
        moved.starts_with("# 451-x - tasks-done.md, part 3 (T8 to T9)"),
        "{moved}"
    );
    assert!(
        moved.contains("- [x] T9 done on staging") && !moved.contains("T8 done"),
        "{moved}"
    );
}

// The tick archived T8 into a part the base already held, so no part is added and `staging`'s keeps its name: `staging`'s part keeps T9
// alone at its own name, T8's box cut from it.
#[test]
fn a_twice_archived_task_in_a_part_not_renamed_is_cut_in_place() {
    let (_d, root) = tiers("fast-track-archive-fold-in-place");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one: (&str, &[&str]) = ("tasks-done/001-T2-T2.md", &["T2"]);
    let base = commit(&root, &start, &holding(&[one], "the note\n", ""));
    let ours = commit(
        &root,
        &base,
        &holding(
            &[one, ("tasks-done/002-T8-T9.md", &["T8", "T9"])],
            "staging's\n",
            "",
        ),
    );
    let theirs = commit(
        &root,
        &base,
        &holding(
            &[("tasks-done/001-T2-T2.md", &["T2", "T8"])],
            "the tick's\n",
            "",
        ),
    );
    let tree = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    let index: serde_json::Value = serde_json::from_str(&show(&root, &tree, "index.json")).unwrap();
    let second = "tasks-done/002-T8-T9.md";
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T9"],
        serde_json::json!([second])
    );
    let kept = show(&root, &tree, second);
    assert!(
        kept.contains("- [x] T9 done") && !kept.contains("T8 done"),
        "{kept}"
    );
}

// Both sides add `002-T5-T5.md` (an add/add conflict on the part) and one more part each: the tick's copy keeps the name, `staging`'s
// twice-archived copy folds into it, and `staging`'s T9 is renumbered after the tick's T8.
#[test]
fn a_part_of_one_name_both_sides_added_keeps_the_tick_s_copy() {
    let (_d, root, tree, index) = both(
        "fast-track-archive-same-name",
        &[
            ("tasks-done/002-T5-T5.md", &["T5"]),
            ("tasks-done/003-T9-T9.md", &["T9"]),
        ],
        &[
            ("tasks-done/002-T5-T5.md", &["T5"]),
            ("tasks-done/003-T8-T8.md", &["T8"]),
        ],
    );
    let want = [
        "001-T2-T2.md",
        "002-T5-T5.md",
        "003-T8-T8.md",
        "004-T9-T9.md",
    ];
    assert_eq!(parts_in(&root, &tree), want);
    let names: Vec<String> = want.iter().map(|p| format!("tasks-done/{p}")).collect();
    assert_eq!(index["parts"]["tasks-done.md"], serde_json::json!(names));
    let kept = show(&root, &tree, "tasks-done/002-T5-T5.md");
    assert!(
        kept.contains("- [x] T5 done on the tick") && !kept.contains("<<<"),
        "{kept}"
    );
}

// A part of one name whose `staging` copy holds T6, which the tick's (T5, T7) does not: the tick's copy keeps the name, `staging`'s is
// split out as part 3 with T6 alone.
#[test]
fn a_part_of_one_name_holding_another_task_splits_it_out() {
    let (_d, root, tree, index) = both(
        "fast-track-archive-same-mixed",
        &[("tasks-done/002-T5-T7.md", &["T5", "T6", "T7"])],
        &[("tasks-done/002-T5-T7.md", &["T5", "T7"])],
    );
    let third = "tasks-done/003-T5-T7.md";
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T6"],
        serde_json::json!([third])
    );
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T5"],
        serde_json::json!(["tasks-done/002-T5-T7.md"])
    );
    let kept = show(&root, &tree, "tasks-done/002-T5-T7.md");
    assert!(
        kept.contains("- [x] T5 done on the tick") && !kept.contains("<<<"),
        "{kept}"
    );
    let moved = show(&root, &tree, third);
    assert!(
        moved.starts_with("# 451-x - tasks-done.md, part 3 (T5 to T7)"),
        "{moved}"
    );
    assert!(
        moved.contains("- [x] T6 done on staging") && !moved.contains("T5 done"),
        "{moved}"
    );
}

// The part of one name alone in conflict (both indexes and notes alike): the tick's copy is kept.
#[test]
fn a_part_of_one_name_alone_in_conflict_keeps_the_tick_s_copy() {
    let (_d, root) = tiers("fast-track-archive-same-alone");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one: (&str, &[&str]) = ("tasks-done/001-T2-T2.md", &["T2"]);
    let two = [one, ("tasks-done/002-T5-T5.md", &["T5"][..])];
    let base = commit(&root, &start, &holding(&[one], "the note\n", ""));
    let ours = commit(&root, &base, &holding(&two, "the note\n", " on staging"));
    let theirs = commit(&root, &base, &holding(&two, "the note\n", " on the tick"));
    let tree = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    let kept = show(&root, &tree, "tasks-done/002-T5-T5.md");
    assert!(
        kept.contains("- [x] T5 done on the tick") && !kept.contains("<<<"),
        "{kept}"
    );
}

// What the rule leaves is said with its path: a side lacking the index, an index not JSON, a part the merged index does not
// name, a part one side removed.
#[test]
fn an_archive_index_the_rule_cannot_merge_is_said_with_its_path() {
    let (_d, root) = tiers("fast-track-archive-left");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one = ("tasks-done/001-T2-T2.md", "T2");
    let base = commit(&root, &start, &archive(&[one], "the note\n"));
    let merged = |a: &str, b: &str| {
        super::super::spec_files::merged(&root, a, b)
            .unwrap()
            .unwrap_err()
    };
    let theirs = commit(
        &root,
        &base,
        &archive(&[one, ("tasks-done/002-T8-T8.md", "T8")], "the tick's\n"),
    );
    // a file in the archive no index names, added on both sides
    let stray = format!("{AT}/tasks-done/stray.md");
    let a = commit(&root, &base, &[(stray.clone(), "a\n".to_owned())]);
    let b = commit(&root, &base, &[(stray.clone(), "b\n".to_owned())]);
    assert_eq!(
        merged(&a, &b),
        format!("{stray} (a part the merged index does not name)")
    );
    // a part `staging` changed and the commit taken in removed
    let part = format!("{AT}/{}", one.0);
    let changed = commit(&root, &base, &[(part.clone(), "changed\n".to_owned())]);
    git(&root, &["checkout", "-q", "--detach", &base]);
    git(&root, &["rm", "-q", &part]);
    git(&root, &["commit", "-qm", "gone"]);
    let removed = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        merged(&changed, &removed),
        format!("{part} (a side lacks it)")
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

// The hand-in and a filing each archived a task, `staging` took both and then a third, so the promotion's merge of the two meets
// `staging` over two merge bases. git's own base of them is a text with conflict markers, which the archive's rule cannot read as JSON,
// and a green snapshot would not be promoted. `staging` holds both sides, so its tree stands.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_and_a_filing_staging_already_holds_both_of_go_onto_develop_with_staging_s_tree_kept() {
    let (_d, root) = tiers("fast-track-archive-held-both");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let one = ("tasks-done/001-T2-T2.md", "T2");
    let (two, filed) = (
        ("tasks-done/002-T8-T8.md", "T8"),
        ("tasks-done/002-T9-T9.md", "T9"),
    );
    let base = commit(&root, &start, &archive(&[one], "the note, one part\n"));
    let green = commit(&root, &base, &archive(&[one, two], "the hand-in's\n"));
    let now = commit(&root, &base, &archive(&[one, filed], "the filing's\n"));
    let both = super::super::spec_files::merged(&root, &green, &now)
        .unwrap()
        .unwrap();
    let took = super::super::commit(&root, &both, &[&green, &now], "staging takes it").unwrap();
    let third = ("tasks-done/003-T8-T8.md", "T8");
    let last = ("tasks-done/004-T10-T10.md", "T10");
    let staging = commit(
        &root,
        &took,
        &archive(&[one, filed, third, last], "staging's\n"),
    );
    git(&root, &["update-ref", DEVELOP, &now]);
    git(&root, &["update-ref", STAGING, &staging]);
    let promoted = super::super::promote(&root, &green, &base, &now).unwrap();
    assert!(promoted.is_ok(), "{promoted:?}");
    let to = promoted.unwrap_or_default();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    for held in [&green, &now] {
        assert!(super::holds(&root, held, &to));
    }
    assert!(super::holds(&root, &to, STAGING), "staging holds develop");
    let tree = |at: &str| git(&root, &["rev-parse", &format!("{at}^{{tree}}")]);
    assert_eq!(tree(STAGING), tree(&staging));
}

// Both sides renumbered the base's part, each to its own number. The real git follows the renames: the old name conflicts with neither
// side holding it, and one text, the two headers between conflict markers, stands as both new names' stages. The commit taken in keeps
// its part as it has it, `staging`'s copy and the old name are gone, and no marker is written.
#[test]
fn a_part_both_sides_renumbered_apart_keeps_the_copy_of_the_commit_taken_in() {
    let (_d, root) = super::tiers_in(karo_gate_land_base::testkit::repo(
        "fast-track-renumbered-apart",
    ));
    let start = git(&root, &["rev-parse", DEVELOP]);
    let old = "tasks-done/001-T2-T2.md";
    let base = commit(&root, &start, &archive(&[(old, "T2")], "the note\n"));
    // the base's part under the number `n`, the old name gone
    let moved = |n: usize| {
        let to = format!("tasks-done/{n:03}-T2-T2.md");
        git(&root, &["checkout", "-q", "--detach", &base]);
        git(&root, &["rm", "-q", "--", &format!("{AT}/{old}")]);
        let files = [
            (format!("{AT}/index.json"), index(&[(&to, "T2")])),
            (format!("{AT}/INDEX.md"), format!("the note of {n}\n")),
            (format!("{AT}/{to}"), part(n, "T2")),
        ];
        for (path, text) in &files {
            put(&root, path, text);
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "renumbered"]);
        (git(&root, &["rev-parse", "HEAD"]), to)
    };
    let ((ours, mine), (theirs, kept)) = (moved(4), moved(5));
    let tree = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    let listed = git(&root, &["ls-tree", "-r", "--name-only", &tree, AT]);
    assert!(!listed.contains(old) && !listed.contains(&mine), "{listed}");
    assert_eq!(
        show(&root, &tree, &kept).trim_end(),
        part(5, "T2").trim_end()
    );
}
