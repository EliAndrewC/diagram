// A box one side holds in tasks.md and the other holds in its archive, the merge base holding neither: laid by the merge in the archive
// alone. Would catch the promotion of 97e8c879e7, which put 519 T40 on `develop` in both.

use std::path::Path;

use l7r_gate_core::ci::fixtures::git;
use l7r_records::features::archive::tasks_parts::{END, MARK};

use super::super::super::branches::DEVELOP;
use super::{on, tiers, TASKS_MD};

const SPEC: &str = "specs/open/features/451-x";
const PLAN: &str = "specs/open/features/451-x/plan.md";
const PART: &str = "specs/open/features/451-x/tasks/01-T8-to-T8.md";
const OPEN: &str = "# Tasks\n\n- [ ] T7 seven\n      research: rendering\n";
const T8: &str = "- [x] T8 eight\n      research: rendering\n";
const T9: &str = "- [ ] T9 nine\n      research: rendering\n";
const SECTION: &str = "### T8 (a)\n\ntext of T8\n\n";

type Files = Vec<(String, String)>;

// The archive of one part holding `block`, T8's.
fn archived(block: &str) -> Files {
    let part = "tasks-done/001-T8-T8.md";
    let index = serde_json::json!({
        "parts": {"tasks-done.md": [part]}, "tasks": {"tasks-done.md": {"T8": [part]}}, "bound": 20000
    });
    vec![
        (format!("{SPEC}/archive/index.json"), format!("{index}\n")),
        (format!("{SPEC}/archive/INDEX.md"), "the note\n".to_owned()),
        (
            format!("{SPEC}/archive/{part}"),
            format!("# 451-x - tasks-done.md, part 1 (T8 to T8)\n\n{block}"),
        ),
    ]
}

fn tasks(more: &str) -> Files {
    vec![(TASKS_MD.to_owned(), format!("{OPEN}{more}"))]
}

// T8's `block` rolled over into a part that tasks.md lists before T7, `more` after it.
fn part(block: &str, more: &str) -> Files {
    vec![
        (PART.to_owned(), format!("# part\n\n{block}")),
        (TASKS_MD.to_owned(), format!("{}{more}", split())),
    ]
}

// The base's tasks.md with the part listed.
fn split() -> String {
    let list = format!("# Tasks\n\n{MARK}\n- `tasks/01-T8-to-T8.md`\n{END}\n");
    OPEN.replacen("# Tasks\n\n", &list, 1)
}

fn commit(root: &Path, at: &str, files: &[Files]) -> String {
    let files: Vec<(&str, &str)> = files
        .iter()
        .flatten()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    on(root, at, &files)
}

fn show(root: &Path, at: &str, path: &str) -> String {
    git(root, &["show", &format!("{at}:{path}")])
}

// The merge of `ours` and `theirs`, each on one base whose tasks.md holds T7 alone: the merged tree, or why not.
fn merge(root: &Path, ours: &[Files], theirs: &[Files]) -> Result<String, String> {
    let start = git(root, &["rev-parse", DEVELOP]);
    let base = commit(root, &start, &[tasks("")]);
    let (ours, theirs) = (commit(root, &base, ours), commit(root, &base, theirs));
    super::super::spec_files::merged(root, &ours, &theirs).unwrap()
}

// T8 once in the merged tree, in the archive, T9 kept.
#[track_caller]
fn in_the_archive_alone(root: &Path, of: &str) {
    let want = format!("{OPEN}{T9}");
    assert_eq!(show(root, of, TASKS_MD), want.trim_end());
    let held = show(
        root,
        of,
        "specs/open/features/451-x/archive/tasks-done/001-T8-T8.md",
    );
    assert_eq!(held.matches("T8 eight").count(), 1, "{held}");
}

#[test]
fn a_box_the_other_side_archived_is_left_out_whichever_side_holds_it_and_whatever_its_mark() {
    let (_d, root) = tiers("archived-box-sides");
    let open = T8.replace("[x]", "[ ]");
    for block in [T8, open.as_str()] {
        // the box beside a new one of the archiving side (a conflict), and the archiving side's tasks.md as the base's
        let boxed = [tasks(&format!("{block}{T9}"))];
        for archiving in [
            vec![archived(T8), tasks(T9)],
            vec![archived(T8), tasks("\n")],
        ] {
            let of = merge(&root, &boxed, &archiving).unwrap();
            assert!(!show(&root, &of, TASKS_MD).contains("T8"));
            assert!(show(&root, &of, TASKS_MD).contains("T9 nine"));
        }
        let of = merge(&root, &boxed, &[archived(T8)]).unwrap();
        in_the_archive_alone(&root, &of);
        let of = merge(&root, &[archived(T8)], &boxed).unwrap();
        in_the_archive_alone(&root, &of);
    }
}

// Would catch the plan's section of such a task laid beside its archived one, were the archive markers' rule to stop settling it.
#[test]
fn its_plan_section_goes_with_the_archive_too() {
    let (_d, root) = tiers("archived-box-plan");
    let plan = |more: &str| vec![(PLAN.to_owned(), format!("# Plan\n\n{more}"))];
    let start = git(&root, &["rev-parse", DEVELOP]);
    let base = commit(&root, &start, &[tasks(""), plan("")]);
    let marker = "<!-- plan-archive: archived 2026-12-23 -->\n";
    let done = vec![(
        format!("{SPEC}/archive/plan-done/001-T8-T8.md"),
        format!("# part\n\n{SECTION}"),
    )];
    let ours = commit(&root, &base, &[tasks(&format!("{T8}{T9}")), plan(SECTION)]);
    let theirs = commit(&root, &base, &[archived(T8), done, plan(marker)]);
    let of = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    in_the_archive_alone(&root, &of);
    let held = show(&root, &of, PLAN);
    assert!(!held.contains("### T8"), "{held}");
}

#[test]
fn a_box_in_a_rolled_over_part_is_left_out_beside_the_archive_and_stands_beside_tasks_md() {
    let (_d, root) = tiers("archived-box-part");
    let of = merge(&root, &[part(T8, T9)], &[archived(T8)]).unwrap();
    assert_eq!(
        show(&root, &of, TASKS_MD),
        format!("{}{T9}", split()).trim_end()
    );
    assert_eq!(show(&root, &of, PART), "# part");
    // one side's part, the other's tasks.md: the part's copy stands
    let of = merge(&root, &[part(T8, "")], &[tasks(&format!("{T8}{T9}"))]).unwrap();
    assert_eq!(
        show(&root, &of, TASKS_MD),
        format!("{}{T9}", split()).trim_end()
    );
    assert!(show(&root, &of, PART).contains("T8 eight"));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn copies_that_differ_stop_the_merge_with_the_path_and_the_box() {
    let (_d, root) = tiers("archived-box-stops");
    let said = |ours: &[Files], theirs: &[Files]| merge(&root, ours, theirs).unwrap_err();
    let other = said(&[tasks("- [ ] T8 another task\n")], &[archived(T8)]);
    assert!(
        other.starts_with(TASKS_MD) && other.contains("two tasks may have taken it"),
        "{other}"
    );
    assert!(other.contains("T8 another task"), "{other}");
    let note = said(
        &[tasks(&format!("{T8}      folded in: a finding\n"))],
        &[archived(T8)],
    );
    assert!(
        note.contains("would be lost: folded in: a finding"),
        "{note}"
    );
    let parted = said(&[part(T8, "")], &[tasks(&T8.replace("[x]", "[ ]"))]);
    assert!(parted.contains("a rolled-over part holds it"), "{parted}");
}

// A finding the archive's copy holds too is not lost, and an id one side already held twice is not this merge's to mend.
#[test]
fn a_finding_the_archive_holds_is_no_stop_and_a_side_s_own_double_stands() {
    let (_d, root) = tiers("archived-box-stands");
    let folded = format!("{T8}      folded in: a finding\n");
    let boxed = format!("{folded}{T9}");
    let of = merge(&root, &[tasks(&boxed)], &[archived(&folded)]).unwrap();
    in_the_archive_alone(&root, &of);
    let own = [tasks(&format!("{T8}{T9}")), archived(T8)];
    let filed = [(format!("{SPEC}/request.md"), "words\n".to_owned())];
    let of = merge(&root, &own, &[filed.to_vec()]).unwrap();
    assert!(show(&root, &of, TASKS_MD).contains("T8 eight"));
}
