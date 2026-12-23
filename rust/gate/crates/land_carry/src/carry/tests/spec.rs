// The carry's rules for a feature's spec files (451 T300): a plan.md merged by section, a tasks.md whose every open box keeps the
// line under it, a request.md both sides added a dated section to - each a stop of 2026-11-26 the session resolved by hand.

use std::fmt::Write as _;

use super::super::super::tests::has;
use super::super::{boxes as lines_under, keep_both, sections, Kind};
use super::{carried, commit, git, trees, TASKS_MD};

const PLAN: &str = "specs/451-x/plan.md";
const REQUEST: &str = "specs/451-x/request.md";
const RESEARCH: &str = "      research: rendering\n";

// A plan of a preamble and the sections named, each `(id, body)`.
fn plan(sections: &[(&str, &str)]) -> String {
    let mut out = "# Plan\n\n## Task sections\n\n".to_owned();
    for (id, body) in sections {
        let _ = write!(out, "### T{id} (task {id}'s title)\n\n{body} {id}\n\n");
    }
    out
}

fn read(root: &std::path::Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

#[test]
fn a_plan_is_merged_by_section_the_builders_filled_stub_taken_and_the_clones_withdrawn_stub_left_out(
) {
    // RED FIRST (451 T300, 2026-11-26): before `sections::merged` this carry exits 2, "a hunk both sides changed, not only added
    // to" - the stop of T373, T359, T324, T383 and T299's carries. The shape of 781644768b against 1ceb830054's parent: the
    // builder fills its task's stub (T2) and files a task (T5) after the plan's last stub (T3), which the clone meanwhile withdrew
    let (_dir, root, builder) = trees("carry-plan");
    commit(
        &root,
        "the plan",
        &[(PLAN, &plan(&[("1", "done"), ("2", "stub"), ("3", "stub")]))],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let theirs = plan(&[("1", "done"), ("2", "filled"), ("3", "stub"), ("5", "stub")]);
    commit(
        &builder,
        "T2: built",
        &[("rust/held.rs", "fn held() {}\n"), (PLAN, &theirs)],
    );
    commit(
        &root,
        "T3 withdrawn",
        &[(PLAN, &plan(&[("1", "done"), ("2", "stub")]))],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out.lines().count(), 1);
    has(&out, "; resolved specs/451-x/plan.md (by section)\n");
    assert_eq!(
        read(&root, PLAN),
        plan(&[("1", "done"), ("2", "filled"), ("5", "stub")])
    );
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn a_plan_section_both_sides_changed_stops() {
    let (_dir, root, builder) = trees("carry-plan-both");
    commit(
        &root,
        "the plan",
        &[(PLAN, &plan(&[("1", "done"), ("2", "stub")]))],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T2: built",
        &[(PLAN, &plan(&[("1", "done"), ("2", "the builder's")]))],
    );
    commit(
        &root,
        "T2 here",
        &[(PLAN, &plan(&[("1", "done"), ("2", "the clone's")]))],
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        "specs/451-x/plan.md (both sides changed the section `### T2 (task 2's title)`) - nothing was resolved",
    );
}

// A tasks.md of the open boxes named, each with its research line unless listed in `bare`.
fn boxes(ids: &[&str], bare: &[&str]) -> String {
    let mut out = "# Tasks\n\n".to_owned();
    for id in ids {
        let _ = writeln!(out, "- [ ] T{id} a task");
        if !bare.contains(id) {
            out += RESEARCH;
        }
    }
    out
}

#[test]
fn every_open_box_keeps_the_line_under_it_that_either_side_had() {
    // RED FIRST (451 T300): before `boxes::restored` the carried tasks.md leaves T2 bare. The clone's T2 lost its research line to
    // a hand resolution (seven tasks did on 2026-11-26, the conflict block ending between a box and its line); the builder's tree
    // still has it, and each side files a task after the same box, the last
    let (_dir, root, builder) = trees("carry-boxes");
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
        "T3 filed",
        &[(TASKS_MD, &boxes(&["1", "2", "9", "3"], &["2"]))],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(
        read(&root, TASKS_MD),
        boxes(&["1", "2", "9", "3", "4"], &[])
    );
    has(
        &out,
        "; resolved specs/451-x/tasks.md (both sides' list lines)\n",
    );
}

// A request of the dated sections named.
fn request(days: &[&str]) -> String {
    let mut out = "# Request\n\nHis words.\n".to_owned();
    for day in days {
        let _ = write!(out, "\n## 2026-11-26: {day}\n\n> his words on {day}\n");
    }
    out
}

#[test]
fn a_request_both_sides_added_a_dated_section_to_keeps_both() {
    // RED FIRST (451 T300): before the request rule this carry exits 2, "not a tasks.md, plan.md or plan-review.json of a feature"
    // - the stop of T315, T293, T299 and T316's carries
    let (_dir, root, builder) = trees("carry-request");
    commit(&root, "the request", &[(REQUEST, &request(&["one"]))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(&builder, "T3", &[(REQUEST, &request(&["one", "three"]))]);
    commit(&root, "T2", &[(REQUEST, &request(&["one", "two"]))]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved specs/451-x/request.md (both sides' dated sections)\n",
    );
    assert_eq!(read(&root, REQUEST), request(&["one", "two", "three"]));
}

#[test]
fn a_request_section_both_sides_wrote_differently_stops_and_one_both_hold_is_not_doubled() {
    let (_dir, root, builder) = trees("carry-request-same");
    commit(&root, "the request", &[(REQUEST, &request(&["one"]))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T3",
        &[(REQUEST, &request(&["one", "two", "three"]))],
    );
    commit(&root, "T2", &[(REQUEST, &request(&["one", "two", "four"]))]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(
        read(&root, REQUEST),
        request(&["one", "two", "four", "three"])
    );
    // the same heading over different words is a choice between the sides
    commit(
        &builder,
        "T5",
        &[(
            REQUEST,
            &(request(&["one", "two", "three", "five"]) + "more\n"),
        )],
    );
    commit(
        &root,
        "T5 here",
        &[(REQUEST, &request(&["one", "two", "four", "three", "five"]))],
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        "specs/451-x/request.md (both sides added one section, differently: ## 2026-11-26: five)",
    );
}

#[test]
fn sections_merged_takes_each_side_s_change_and_stops_on_a_choice() {
    let ok = |base: &str, ours: &str, theirs: &str| sections::merged(base, ours, theirs).unwrap();
    let stop =
        |base: &str, ours: &str, theirs: &str| sections::merged(base, ours, theirs).unwrap_err();
    let p = |ids: &[(&str, &str)]| plan(ids);
    let base = p(&[("1", "a"), ("2", "b"), ("3", "c")]);
    // the builder removed T2 (folded into T1, which it filled); the clone added T4 and left the rest alone
    assert_eq!(
        ok(
            &base,
            &p(&[("1", "a"), ("2", "b"), ("3", "c"), ("4", "d")]),
            &p(&[("1", "filled"), ("3", "c")])
        ),
        p(&[("1", "filled"), ("3", "c"), ("4", "d")])
    );
    // the clone changed T3 and removed T2, which the builder left alone; each side added the same T5; the builder's T6 is appended
    assert_eq!(
        ok(
            &base,
            &p(&[("1", "a"), ("3", "more"), ("5", "e")]),
            &p(&[("1", "a"), ("2", "b"), ("3", "c"), ("5", "e"), ("6", "f")])
        ),
        p(&[("1", "a"), ("3", "more"), ("5", "e"), ("6", "f")])
    );
    // both sides wrote one change; a section of several headings is one; a blank line is put before an appended section
    let headed = "# Plan\n\n### T1 (a)\n\none\n\n### T1 Approach\n\n1. same\n";
    assert_eq!(
        ok(
            headed,
            &headed.replace("one", "two"),
            &(headed.replace("one", "two") + "\n### T2\n")
        ),
        headed.replace("one", "two") + "\n### T2\n"
    );
    // the opening: the side that changed it; both the same; a plan of no opening and no section
    let top = |text: &str, to: &str| text.replace("# Plan", to);
    assert_eq!(
        ok(&base, &top(&base, "# Ours"), &base),
        top(&base, "# Ours")
    );
    assert_eq!(
        ok(&base, &base, &top(&base, "# Theirs")),
        top(&base, "# Theirs")
    );
    assert_eq!(
        ok(&base, &top(&base, "# Same"), &top(&base, "# Same")),
        top(&base, "# Same")
    );
    assert_eq!(ok("", "", "### T7\n"), "### T7\n");
    // every choice between the sides stops, named
    let one = |body: &str| p(&[("1", body), ("2", "b"), ("3", "c")]);
    let less = p(&[("2", "b"), ("3", "c")]);
    for (ours, theirs, why) in [
        (
            top(&base, "# Ours"),
            top(&base, "# Theirs"),
            "both sides changed the text before the first task's section",
        ),
        (
            one("ours"),
            one("theirs"),
            "both sides changed the section `### T1 (task 1's title)`",
        ),
        (
            one("ours"),
            less.clone(),
            "the builder removed the section `### T1 (task 1's title)`, which the clone changed",
        ),
        (
            less,
            one("theirs"),
            "the builder changed the section `### T1 (task 1's title)`, which the clone removed",
        ),
        (
            base.clone() + "### T8\n\nours\n",
            base.clone() + "### T8\n\ntheirs\n",
            "both sides wrote the section `### T8`, differently",
        ),
        (
            base.clone() + "### T1 (task 1's title)\n",
            base.clone(),
            "the clone's side holds the heading `### T1 (task 1's title)` twice, over different texts",
        ),
        (
            base.clone(),
            base.clone() + "### T1 (task 1's title)\n",
            "the builder's side holds the heading `### T1 (task 1's title)` twice, over different texts",
        ),
        // a stub both sides filled, each under its own heading
        (
            p(&[("1", "a"), ("2", "b"), ("3", "c")]).replace("(task 1's title)", "(ours)"),
            p(&[("1", "a"), ("2", "b"), ("3", "c")]).replace("(task 1's title)", "(theirs)"),
            "both sides replaced the section `### T1 (task 1's title)`, differently",
        ),
    ] {
        assert_eq!(stop(&base, &ours, &theirs), why);
    }
    assert_eq!(
        stop(&(base.clone() + "### T1 (task 1's title)\n"), &base, &base),
        "the carried commit's parent holds the heading `### T1 (task 1's title)` twice, over different texts"
    );
}

#[test]
fn a_section_appended_after_text_with_no_blank_line_at_its_end_gets_one() {
    // the clone's last section ends at its last line, as a plan whose file ends there does; the builder left it alone and wrote T2
    // after it: the merge takes the clone's text and puts the blank line a heading needs before the appended section
    let base = "# Plan\n\n### T1 (a)\n\none\n";
    let theirs = format!("{base}\n### T2 (b)\n\ntwo\n");
    assert_eq!(sections::merged(base, base, &theirs).unwrap(), theirs);
    // the same where the clone changed its section: its words, then the blank line, then the builder's section
    let ours = base.replace("one", "more");
    assert_eq!(
        sections::merged(base, &ours, &theirs).unwrap(),
        "# Plan\n\n### T1 (a)\n\nmore\n\n### T2 (b)\n\ntwo\n"
    );
}

#[test]
fn a_bare_open_box_takes_back_the_lines_a_side_holds_under_it() {
    let full = boxes(&["1", "2"], &[]);
    let physical = full.replace(RESEARCH, "      research: physical\n      - [ ] searched\n");
    // the first side's lines first; a ticked box, a box no side holds lines under and a box with its lines are left alone
    let merged =
        "- [ ] T1 a task\n- [x] T2 a task\n- [ ] T7 a task\n- [ ] T2 a task\n      its own\n";
    assert_eq!(
        lines_under::restored(merged, [&physical, &full]),
        "- [ ] T1 a task\n      research: physical\n      - [ ] searched\n- [x] T2 a task\n- [ ] T7 a task\n- [ ] T2 a task\n      its own\n"
    );
    assert_eq!(lines_under::restored(merged, ["", ""]), merged);
    // a bare box that ends the file without a line end
    assert_eq!(
        lines_under::restored("- [ ] T1 a task", ["", &full]),
        format!("- [ ] T1 a task\n{RESEARCH}")
    );
}

#[test]
fn a_tasks_git_merged_cleanly_beside_a_conflict_keeps_its_boxes_lines_too() {
    // the shape of 42444a9899 against d217a39fad's parent: the plan conflicts, the tasks merge cleanly - the clone's bare T2 kept
    // bare by git, the builder's tree holding its line - and a tasks.md with nothing to restore is left as git merged it
    let (_dir, root, builder) = trees("carry-boxes-clean");
    let other = "specs/452-y/tasks.md";
    let stubs = |ids: &[&str]| plan(&ids.iter().map(|id| (*id, "stub")).collect::<Vec<_>>());
    commit(
        &root,
        "the spec",
        &[
            (TASKS_MD, &boxes(&["1", "2", "9"], &[])),
            (other, &boxes(&["1"], &[])),
            (PLAN, &stubs(&["1", "2"])),
        ],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T4 and T5 filed",
        &[
            (TASKS_MD, &boxes(&["1", "2", "9", "4"], &[])),
            (other, &boxes(&["1", "5"], &[])),
            (PLAN, &stubs(&["1", "2", "4"])),
        ],
    );
    commit(
        &root,
        "T2 withdrawn, T3 filed",
        &[
            (TASKS_MD, &boxes(&["3", "1", "2", "9"], &["2"])),
            (PLAN, &stubs(&["1"])),
        ],
    );
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "; resolved specs/451-x/plan.md (by section), specs/451-x/tasks.md (a bare box's lines restored)\n");
    assert_eq!(
        read(&root, TASKS_MD),
        boxes(&["3", "1", "2", "9", "4"], &[])
    );
    assert_eq!(read(&root, other), boxes(&["1", "5"], &[]));
    assert_eq!(read(&root, PLAN), stubs(&["1", "4"]));
}

#[test]
fn a_tasks_md_of_a_pick_git_merged_wholly_cleanly_keeps_its_boxes_lines_too() {
    // RED FIRST (468 T05, 2026-12-01): before the clean pick restored its boxes, the carry exits 0 with T2 still bare - a pick with
    // no conflict at all was committed by `taken::picked` before any rule ran, so the restoring beside a conflict never saw it. The
    // clone's T2 lost its research line, the builder's tree holds it, and the builder files T4 after T9: git merges it cleanly
    let (_dir, root, builder) = trees("carry-boxes-wholly-clean");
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
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(
        read(&root, TASKS_MD),
        boxes(&["3", "1", "2", "9", "4"], &[])
    );
    has(
        &out,
        "; resolved specs/451-x/tasks.md (a bare box's lines restored)\n",
    );
    // committed, nothing left staged or changed in the tree
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

// A plan of the `### ` headings named, each section's body its heading's last word.
fn headed(heads: &[&str]) -> String {
    let mut out = "# Plan\n\n".to_owned();
    for head in heads {
        let word = head.rsplit(' ').next().unwrap_or_default();
        let _ = write!(out, "### {head}\n\n{word}\n\n");
    }
    out
}

#[test]
fn a_plan_whose_tasks_sections_stand_apart_is_merged_by_heading_and_put_together() {
    // RED FIRST (451 T419, 2026-11-27): before the merge keyed by heading this carry exits 2, "the carried commit's parent holds
    // T1's sections in two places" - the stop of T308's carry (T394's part B at the plan's end on its commit's parent), and with
    // the parent's in place, the clone's (T355's: T399's part B appended at the end) and the builder's, each a task's part B
    // written after a round arbiter's ruling where its other sections are not
    let (_dir, root, builder) = trees("carry-plan-apart");
    let base = headed(&[
        "T1 (one)",
        "T1 Approach",
        "T2 (<why: stub>)",
        "T2 Approach",
        "T3 (three)",
        "T1 part B (01:51Z)",
    ]);
    commit(&root, "the plan", &[(PLAN, &base)]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    // the builder fills T2's stub (a new heading line), writes T2's part B at the end and files T5
    let theirs = headed(&[
        "T1 (one)",
        "T1 Approach",
        "T2 (filled)",
        "T2 Approach",
        "T3 (three)",
        "T1 part B (01:51Z)",
        "T2 part B (02:00Z)",
        "T5 (<why: stub>)",
    ]);
    commit(
        &builder,
        "T2: built",
        &[("rust/held.rs", "fn held() {}\n"), (PLAN, &theirs)],
    );
    // the clone files T4 and writes T3's part B at the end
    let ours = headed(&[
        "T1 (one)",
        "T1 Approach",
        "T2 (<why: stub>)",
        "T2 Approach",
        "T3 (three)",
        "T4 (<why: stub>)",
        "T1 part B (01:51Z)",
        "T3 part B (01:52Z)",
    ]);
    commit(&root, "T4 filed", &[(PLAN, &ours)]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "; resolved specs/451-x/plan.md (by section)");
    assert_eq!(
        read(&root, PLAN),
        headed(&[
            "T1 (one)",
            "T1 Approach",
            "T1 part B (01:51Z)",
            "T2 (filled)",
            "T2 Approach",
            "T2 part B (02:00Z)",
            "T3 (three)",
            "T3 part B (01:52Z)",
            "T4 (<why: stub>)",
            "T5 (<why: stub>)",
        ])
    );
}

#[test]
fn a_tasks_sections_are_put_in_their_order_and_a_tidy_plan_is_left_as_it_is() {
    let ok = |base: &str, ours: &str, theirs: &str| sections::merged(base, ours, theirs).unwrap();
    let tidy = headed(&[
        "T1 (one)",
        "T1 notes",
        "T1 Approach",
        "T1 Performance checklist",
        "T1 part 2 (two)",
        "T1 part 2 Approach",
        "T1 part 3 (three)",
        "T1 part B (a)",
        "T1 part B (b)",
        "T2, T3 (bundle)",
        "T2, T3 Approach",
        "T2, T3 Performance checklist",
        "T2, T3 part B (c)",
        "T4",
    ]);
    assert_eq!(ok(&tidy, &tidy, &tidy), tidy);
    // the clone's side shuffled within each task: put back in order, each kind in the order it stood
    let shuffled = headed(&[
        "T1 part B (a)",
        "T1 part 3 (three)",
        "T1 part 2 Approach",
        "T1 Performance checklist",
        "T1 (one)",
        "T1 notes",
        "T2, T3 part B (c)",
        "T1 Approach",
        "T4",
        "T1 part 2 (two)",
        "T2, T3 Performance checklist",
        "T2, T3 (bundle)",
        "T2, T3 Approach",
        "T1 part B (b)",
    ]);
    assert_eq!(ok(&tidy, &shuffled, &tidy), tidy);
}

#[test]
fn a_long_heading_is_named_by_its_first_sixty_characters() {
    let long = format!("T1 ({})", "x".repeat(80));
    let base = headed(&[&long]);
    let stop = sections::merged(
        &base,
        &(base.clone() + "ours\n"),
        &(base.clone() + "theirs\n"),
    );
    let cut: String = format!("### {long}").chars().take(60).collect();
    assert_eq!(
        stop.unwrap_err(),
        format!("both sides changed the section `{cut}...`")
    );
}

#[test]
fn keep_both_takes_whole_request_sections_both_sides_added() {
    let hunk = |ours: &str, theirs: &str| {
        format!("top\n<<<<<<< a\n{ours}||||||| o\n=======\n{theirs}>>>>>>> b\nend\n")
    };
    let both = |ours: &str, theirs: &str| keep_both(&hunk(ours, theirs), Kind::Request);
    // the clone's side opening without a blank line (4e198492c0 against ca16aed82a's parent), the builder's with one
    assert_eq!(
        both("## one\n\n> a\n", "\n## two\n\n> b\n"),
        Ok("top\n## one\n\n> a\n\n## two\n\n> b\nend\n".to_owned())
    );
    // each side opening with one (e00df64894 against 1783cf6eed's parent): one blank line between them, not two
    assert_eq!(
        both("\n## one\n\n> a\n", "\n## two\n\n> b\n"),
        Ok("top\n\n## one\n\n> a\n\n## two\n\n> b\nend\n".to_owned())
    );
    // prose that is no section
    assert_eq!(
        both("## one\n", "A paragraph.\n"),
        Err("an added block that is no `## ` section: A paragraph.".to_owned())
    );
    // a side of blank lines only
    assert_eq!(
        both("## one\n", "\n"),
        Ok("top\n## one\n\nend\n".to_owned())
    );
}

// An archive marker the landing writes where it moved sections out (feature 375 FR-044).
fn moved(range: &str) -> String {
    format!(
        "<!-- plan-archive: {range} moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->\n"
    )
}

#[test]
fn a_filled_stub_whose_section_the_landing_wrote_an_archive_marker_into_is_taken_with_the_clones_markers(
) {
    // RED FIRST (461 T74, 2026-11-28), the T71 case: e26824a7a8 against its parent and 1f176fa5ea, where the landing archived
    // T64 and T70 (their markers on T63's tail) and T72 (its marker on the tail of T71's Approach stub, the builder's to fill).
    // Before the rule this stopped, "both sides changed the section `### T71 Approach (checklist part A)`"
    let tail = |ranges: &[&str]| ranges.iter().map(|r| moved(r)).collect::<String>();
    let t63 = "### T63 (done)\n\n1. kept\n\n";
    let t64 = format!(
        "### T64 Approach (checklist part A)\n\n1. done\n\n{}\n",
        tail(&["T65 to T16", "T69 to T65"])
    );
    let t70 =
        "### T70 (finished)\n\nfinished\n\n### T70 Approach (checklist part A)\n\n1. finished\n\n";
    let stub = "### T71 (<why>)\n\n- **Approach**: <what>.\n\n### T71 Approach (checklist part A)\n\n1. <goal>\n";
    let filled = "### T71 (the reason)\n\n- **Approach**: what.\n\n### T71 Approach (checklist part A)\n\n1. goal\n";
    let base = format!("# Plan\n\n{t63}{t64}{t70}{stub}");
    let ours = format!(
        "# Plan\n\n{t63}{}{stub}\n\n{}",
        tail(&["T64 to T21", "T70 to T33"]),
        tail(&["T72 to T72"])
    );
    let theirs = format!("# Plan\n\n{t63}{t64}{t70}{filled}");
    assert_eq!(
        sections::merged(&base, &ours, &theirs).unwrap(),
        // the filled stub's heading is new, so it is placed with its blank line before it
        format!(
            "# Plan\n\n{t63}{}\n{filled}\n\n{}",
            tail(&["T64 to T21", "T70 to T33"]),
            tail(&["T72 to T72"])
        )
    );
}

#[test]
fn a_sections_archive_markers_are_the_clones_and_its_words_are_merged_apart_from_them() {
    let ok = |base: &str, ours: &str, theirs: &str| sections::merged(base, ours, theirs).unwrap();
    let stop =
        |base: &str, ours: &str, theirs: &str| sections::merged(base, ours, theirs).unwrap_err();
    let m = |r: &str| moved(r);
    let (a, b) = (m("T2 to T2"), m("T3 to T4"));
    // the mirror: the builder filled T1, its tail still the base's marker; the clone's T1 holds another: the clone's is kept
    let base = format!("# Plan\n\n### T1 (a)\n\nstub\n\n{a}\n### T5 (e)\n\ne\n");
    let ours = base.replace(&a, &b);
    let theirs = base.replace("stub", "filled");
    assert_eq!(ok(&base, &ours, &theirs), ours.replace("stub", "filled"));
    // the builder took the base's marker out and the clone's holds none: the builder's text as it is
    let ours = base.replace(&a, "");
    let theirs = ours.replace("stub", "filled");
    assert_eq!(ok(&base, &ours, &theirs), theirs);
    // the builder changed only a marker: the clone's text
    let ours = base.replace("e\n", "more\n");
    assert_eq!(ok(&base, &ours, &base.replace(&a, &b)), ours);
    // the clone archived T5, its marker on T1's tail, and the builder changed T5's words: that still stops
    let ours = format!("# Plan\n\n### T1 (a)\n\nstub\n\n{a}{}", m("T5 to T5"));
    assert_eq!(
        stop(&base, &ours, &base.replace("\ne\n", "\nfilled\n")),
        "the builder changed the section `### T5 (e)`, which the clone removed"
    );
    // the clone's markers among a section's words, where the builder's words are taken: no rule places them
    let ours = base.replace(&a, &format!("{b}words\n"));
    let base = base.replace(&a, "words\n");
    assert_eq!(
        stop(&base, &ours, &base.replace("stub", "filled")),
        "the clone's archive markers stand among the words of the section `### T1 (a)`"
    );
    // the builder removed a section the clone wrote a marker into: the marker goes to the text before it, the opening for
    // the first
    let base = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n";
    let ours = format!("{base}{a}");
    assert_eq!(
        ok(base, &ours, "# Plan\n\n### T1 (a)\n\none\n\n"),
        format!("# Plan\n\n### T1 (a)\n\none\n\n{a}")
    );
    let ours = base.replace("one\n", &format!("one\n{a}"));
    assert_eq!(
        ok(base, &ours, "# Plan\n\n### T2 (b)\n\ntwo\n"),
        format!("# Plan\n\n{a}\n### T2 (b)\n\ntwo\n")
    );
    // the opening: the builder's words, the clone's marker after them
    let base = "# Plan\n\n### T1 (a)\n\none\n";
    assert_eq!(
        ok(
            base,
            &base.replace("# Plan\n\n", &format!("# Plan\n\n{a}")),
            &base.replace("# Plan", "# Ours")
        ),
        base.replace("# Plan\n\n", &format!("# Ours\n\n{a}"))
    );
    // a section each side added, the same words but for the clone's marker: the clone's
    let ours = format!("{base}\n### T2 (b)\n\ntwo\n{a}");
    assert_eq!(
        ok(base, &ours, &format!("{base}\n### T2 (b)\n\ntwo\n")),
        ours
    );
}

#[test]
fn a_tasks_part_the_work_removes_is_carried_removed() {
    // RED FIRST (485 T176, 2026-12-16): before `clean_boxes` passed over a part the commit removes, this carry exits non-zero on
    // "No such file or directory" - it read each tasks.md and tasks part the commit names from the tree, the removed one too, so
    // 485 T176's hand-in of three stale `tasks/` parts' removal stopped, its work put back uncommitted
    let (_dir, root, builder) = trees("carry-tasks-part-removed");
    let part = "specs/451-x/tasks/02-t5.md";
    commit(
        &root,
        "a stale part",
        &[(TASKS_MD, &boxes(&["1"], &[])), (part, &boxes(&["5"], &[]))],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    git(&builder, &["rm", "-q", part]);
    git(&builder, &["commit", "-q", "-m", "the stale part removed"]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(!root.join(part).exists());
    assert_eq!(read(&root, TASKS_MD), boxes(&["1"], &[]));
}
