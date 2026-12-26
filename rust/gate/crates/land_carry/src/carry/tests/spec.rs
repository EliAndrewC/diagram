// The carry's rules for a feature's spec files: a plan.md is merged by section, every open box of a tasks.md keeps the line under it,
// and a request.md to which both sides added a dated section keeps both.

use std::fmt::Write as _;

use super::super::super::tests::has;
use super::super::{boxes as lines_under, keep_both, sections, Kind};
use super::{carried, carried_by_every_rule, commit, git, trees, TASKS_MD};

const PLAN: &str = "specs/open/features/451-x/plan.md";
const REQUEST: &str = "specs/open/features/451-x/request.md";
const RESEARCH: &str = "      research: rendering\n";

// A plan of a preamble and the sections named, each given as `(id, body)`.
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
    // The builder fills its task's stub (T2) and files a task (T5) after the plan's last stub (T3), which the clone meanwhile withdrew.
    // This test catches a carry that reads plan.md by lines, where this is a hunk that both sides changed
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
    let (code, out, err) = carried_by_every_rule(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out.lines().count(), 1);
    has(
        &out,
        "; resolved specs/open/features/451-x/plan.md (by section)\n",
    );
    assert_eq!(
        read(&root, PLAN),
        plan(&[("1", "done"), ("2", "filled"), ("5", "stub")])
    );
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn a_plan_section_both_sides_changed_stops() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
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
        "specs/open/features/451-x/plan.md (both sides changed the section `### T2 (task 2's title)`) - nothing was resolved",
    );
}

// A tasks.md of the open boxes named, each with its research line unless `bare` lists it.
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
    // The clone's T2 has lost its research line, as happens where a hand resolves a conflict block that ends between a box and its line.
    // The builder's tree still has the line, and each side files a task after the same last box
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
        "; resolved specs/open/features/451-x/tasks.md (both sides' list lines)\n",
    );
}

// A request with the dated sections named.
fn request(days: &[&str]) -> String {
    let mut out = "# Request\n\nHis words.\n".to_owned();
    for day in days {
        let _ = write!(out, "\n## 2026-11-26: {day}\n\n> his words on {day}\n");
    }
    out
}

#[test]
fn a_request_both_sides_added_a_dated_section_to_keeps_both() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // this test catches a carry with no rule for a request.md
    let (_dir, root, builder) = trees("carry-request");
    commit(&root, "the request", &[(REQUEST, &request(&["one"]))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(&builder, "T3", &[(REQUEST, &request(&["one", "three"]))]);
    commit(&root, "T2", &[(REQUEST, &request(&["one", "two"]))]);
    let (code, out, err) = carried_by_every_rule(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved specs/open/features/451-x/request.md (both sides' dated sections)\n",
    );
    assert_eq!(read(&root, REQUEST), request(&["one", "two", "three"]));
}

#[test]
fn a_request_section_both_sides_wrote_differently_stops_and_one_both_hold_is_not_doubled() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let (_dir, root, builder) = trees("carry-request-same");
    commit(&root, "the request", &[(REQUEST, &request(&["one"]))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T3",
        &[(REQUEST, &request(&["one", "two", "three"]))],
    );
    commit(&root, "T2", &[(REQUEST, &request(&["one", "two", "four"]))]);
    let (code, out, err) = carried_by_every_rule(&root, &builder);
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
    let (code, _, err) = carried_by_every_rule(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        "specs/open/features/451-x/request.md (both sides added one section, differently: ## 2026-11-26: five)",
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
    // The clone changed T3 and removed T2, which the builder left alone. Each side added the same T5, and the builder's T6 is appended
    assert_eq!(
        ok(
            &base,
            &p(&[("1", "a"), ("3", "more"), ("5", "e")]),
            &p(&[("1", "a"), ("2", "b"), ("3", "c"), ("5", "e"), ("6", "f")])
        ),
        p(&[("1", "a"), ("3", "more"), ("5", "e"), ("6", "f")])
    );
    // a change that both sides wrote alike is taken once, a section of several headings is one, and a blank line is put before an
    // appended section
    let headed = "# Plan\n\n### T1 (a)\n\none\n\n### T1 Approach\n\n1. same\n";
    assert_eq!(
        ok(
            headed,
            &headed.replace("one", "two"),
            &(headed.replace("one", "two") + "\n### T2\n")
        ),
        headed.replace("one", "two") + "\n### T2\n"
    );
    // the opening is taken from the side that changed it, and where both changed it alike; a plan may have no opening and no section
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
    // every choice between the sides stops, and is named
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
    // The clone's last section ends at its last line, as in a plan whose file ends there. The builder left it alone and wrote T2 after
    // it. The merge takes the clone's text and puts the blank line that a heading needs before the appended section
    let base = "# Plan\n\n### T1 (a)\n\none\n";
    let theirs = format!("{base}\n### T2 (b)\n\ntwo\n");
    assert_eq!(sections::merged(base, base, &theirs).unwrap(), theirs);
    // the same where the clone changed its section: its words, the blank line, then the builder's section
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
    // the first side's lines are taken first; a ticked box, a box under which no side holds lines and a box with its lines stay as
    // they are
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
    // The plan conflicts and the tasks merge cleanly: git keeps the clone's bare T2 bare, though the builder's tree holds its line. A
    // tasks.md with nothing to restore is left as git merged it
    let (_dir, root, builder) = trees("carry-boxes-clean");
    let other = "specs/open/features/452-y/tasks.md";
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
    let (code, out, err) = carried_by_every_rule(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "; resolved specs/open/features/451-x/plan.md (by section), specs/open/features/451-x/tasks.md (a bare box's lines restored)\n");
    assert_eq!(
        read(&root, TASKS_MD),
        boxes(&["3", "1", "2", "9", "4"], &[])
    );
    assert_eq!(read(&root, other), boxes(&["1", "5"], &[]));
    assert_eq!(read(&root, PLAN), stubs(&["1", "4"]));
}

#[test]
fn a_tasks_md_of_a_pick_git_merged_wholly_cleanly_keeps_its_boxes_lines_too() {
    // The clone's T2 has lost its research line, which the builder's tree holds, and the builder files T4 after T9, which git merges
    // cleanly. This test catches a clean pick that is committed before any rule runs, and so leaves T2 bare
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
        "; resolved specs/open/features/451-x/tasks.md (a bare box's lines restored)\n",
    );
    // the work is committed, and nothing is left staged or changed in the tree
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

// A plan of the `### ` headings named, with the last word of each heading as its section's body.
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
    // A task's part B is written after a round arbiter's ruling, and may stand at the plan's end, apart from the task's other
    // sections. It does so here in the commit's parent, in the clone and in the builder's tree. The merge is keyed by heading, so this
    // test catches a stop on a task whose sections stand in two places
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
    // the builder fills T2's stub under a new heading line, writes T2's part B at the end and files T5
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
    let (code, out, err) = carried_by_every_rule(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved specs/open/features/451-x/plan.md (by section)",
    );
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
    // the sections within each task of the clone's side are shuffled: they are put back in order, those of one kind as they stood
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
    // the clone's added section opens without a blank line, and the builder's with one
    assert_eq!(
        both("## one\n\n> a\n", "\n## two\n\n> b\n"),
        Ok("top\n## one\n\n> a\n\n## two\n\n> b\nend\n".to_owned())
    );
    // both open with a blank line: one stands between them, not two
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

// The archive marker that a landing writes where it moved sections out.
fn moved(range: &str) -> String {
    format!(
        "<!-- plan-archive: {range} moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->\n"
    )
}

#[test]
fn a_filled_stub_whose_section_the_landing_wrote_an_archive_marker_into_is_taken_with_the_clones_markers(
) {
    // The landing archived T64 and T70, with their markers at the end of T63, and T72, with its marker at the end of T71's Approach
    // stub, which the builder fills. This test catches a stop on that stub as a section that both sides changed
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
        // the filled stub's heading is new, so it is placed with a blank line before it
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
    // the other way round: the builder filled T1, whose end still has the base's marker, while the clone's T1 has another, which is kept
    let base = format!("# Plan\n\n### T1 (a)\n\nstub\n\n{a}\n### T5 (e)\n\ne\n");
    let ours = base.replace(&a, &b);
    let theirs = base.replace("stub", "filled");
    assert_eq!(ok(&base, &ours, &theirs), ours.replace("stub", "filled"));
    // the builder took the base's marker out and the clone's text holds none: the builder's text stands as it is
    let ours = base.replace(&a, "");
    let theirs = ours.replace("stub", "filled");
    assert_eq!(ok(&base, &ours, &theirs), theirs);
    // the builder changed only a marker: the clone's text stands
    let ours = base.replace("e\n", "more\n");
    assert_eq!(ok(&base, &ours, &base.replace(&a, &b)), ours);
    // the clone archived T5, with its marker at the end of T1, and the builder changed the words of T5: that still stops
    let ours = format!("# Plan\n\n### T1 (a)\n\nstub\n\n{a}{}", m("T5 to T5"));
    assert_eq!(
        stop(&base, &ours, &base.replace("\ne\n", "\nfilled\n")),
        "the builder changed the section `### T5 (e)`, which the clone removed"
    );
    // the clone's markers stand among a section's words, and the builder's words are taken: no rule can place the markers
    let ours = base.replace(&a, &format!("{b}words\n"));
    let base = base.replace(&a, "words\n");
    assert_eq!(
        stop(&base, &ours, &base.replace("stub", "filled")),
        "the clone's archive markers stand among the words of the section `### T1 (a)`"
    );
    // the builder removed a section into which the clone wrote a marker: the marker goes to the text before it, which for the first
    // section is the opening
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
    // in the opening, the builder's words are taken with the clone's marker after them
    let base = "# Plan\n\n### T1 (a)\n\none\n";
    assert_eq!(
        ok(
            base,
            &base.replace("# Plan\n\n", &format!("# Plan\n\n{a}")),
            &base.replace("# Plan", "# Ours")
        ),
        base.replace("# Plan\n\n", &format!("# Ours\n\n{a}"))
    );
    // each side added a section with the same words but for the clone's marker: the clone's is taken
    let ours = format!("{base}\n### T2 (b)\n\ntwo\n{a}");
    assert_eq!(
        ok(base, &ours, &format!("{base}\n### T2 (b)\n\ntwo\n")),
        ours
    );
}

#[test]
fn a_tasks_part_the_work_removes_is_carried_removed() {
    // This test catches a carry that reads every tasks.md and tasks part that the commit names from the tree, and so fails with "No
    // such file or directory" on a part that the commit removes
    let (_dir, root, builder) = trees("carry-tasks-part-removed");
    let part = "specs/open/features/451-x/tasks/02-t5.md";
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
