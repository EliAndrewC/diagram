// What a block cites, read from where its name points.

use std::path::Path;

use super::super::super::tests::repo;
use super::super::build;
use crate::checks::scratch;

fn under(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, b)| ((*k).to_owned(), (*b).to_owned()))
        .collect()
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap()
}

// A cited task's section archived in a split feature is read from the part the archive's index names for it, and a plan.md heading that
// only mentions the task is not its section.
#[test]
fn an_archived_task_s_section_is_read_through_the_index() {
    let root = repo();
    let (dir, other) = (
        root.join("specs/open/features/461-x"),
        root.join("specs/open/features/451-y"),
    );
    for d in [&dir, &other, &other.join("archive/plan-done")] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(dir.join("plan.md"), "# Plan\n").unwrap();
    std::fs::write(dir.join("spec.md"), "## Requirements\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(
        other.join("plan.md"),
        "# Plan\n\n### T300 (after T274)\n\n- **D3. WRONG, T300's.** x\n",
    )
    .unwrap();
    std::fs::write(
        other.join("archive/plan-done/001-T274-T274.md"),
        "# 451-y - plan-done.md, part 1\n\n### T274 (the sampler)\n\n- **D3. The sampler names itself.** Its pid file.\n",
    )
    .unwrap();
    std::fs::write(
        other.join("archive/index.json"),
        r#"{"parts": {"plan-done.md": ["plan-done/001-T274-T274.md"]}, "tasks": {"plan-done.md": {"T274": ["plan-done/001-T274-T274.md"]}}}"#,
    )
    .unwrap();
    let out = scratch("out");
    let body = "### T61 (x)\n\n2. **The constraints.** 451 T274's D3; 451 T300's D3.\n";
    let m = build(
        &dir,
        &out,
        "T61",
        &under(&[("### T61 (x)", body)]),
        &[],
        "h",
    )
    .unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    let own = cited.contains("<!-- feature 451 T274 -->\n- **D3. The sampler names itself.**");
    assert!(own, "{cited}");
    assert!(cited.contains("<!-- feature 451 T300 -->\n- **D3. WRONG, T300's.**"));
    assert!(!cited.contains("<!-- feature 451 T274 -->\n- **D3. WRONG"));
}

// A decision named with another feature's task, `451 T274's D3 (its gloss), D13 (...), D5`, is that task's section's, from that feature's
// plan.md or plan-done.md, every id of the glossed run; a plan's `### D7 - title` decision is read; a section's own indented `- **D1.`
// decisions are its own; a bare id found nowhere is named NOT FOUND.
#[test]
fn a_decision_named_with_another_feature_s_task_is_that_task_s() {
    let root = repo();
    let (dir, other) = (
        root.join("specs/open/features/461-x"),
        root.join("specs/open/features/451-y"),
    );
    for d in [&dir, &other] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(dir.join("plan.md"), "# Plan\n\n### D1 - OURS ONE\n\nx\n\n### D3 - OURS THREE\n\nx\n\n### D5 - OURS FIVE\n\nx\n\n### D7 - OURS SEVEN\n\nThe repair.\n\n### D13 - OURS THIRTEEN\n\nx\n").unwrap();
    std::fs::write(
        dir.join("spec.md"),
        "## Requirements\n\n- **FR-001**: Ours.\n",
    )
    .unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(
        other.join("plan.md"),
        "# Plan\n\n**D3 - THEIRS PLAN THREE.** x\n",
    )
    .unwrap();
    std::fs::write(other.join("plan-done.md"), "## Done\n\n### T274 (the sampler)\n\n- **Decisions**:\n  - **D3. The sampler names itself.** Its pid file.\n  - **D5. Started through setsid.** Detached.\n  - **D13. The knobs.** Twelve hours.\n").unwrap();
    let out = scratch("out");
    let body = "### T61 (the sampler re-runs)\n\n- **Decisions**:\n  - **D1. Re-exec.** x\n  - **D2. The same process.** As D1 says.\n\n2. **The constraints.** 451 T274's D3 (the pid file names the sampler), D13 (`KARO_SAMPLE_MAX_H` bounds a\n   run), D5 (detached, no inherited descriptor); plan D7; 451 T999's D2; 451 T274's D4; D9.\n";
    let m = build(
        &dir,
        &out,
        "T61",
        &under(&[("### T61 (the sampler re-runs)", body)]),
        &[],
        "h",
    )
    .unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    for theirs in [
        "<!-- feature 451 T274 -->\n  - **D3. The sampler names itself.**",
        "<!-- feature 451 T274 -->\n  - **D5. Started through setsid.**",
        "<!-- feature 451 T274 -->\n  - **D13. The knobs.**",
        "### D7 - OURS SEVEN\n\nThe repair.",
        "- **D2**: NOT FOUND - feature 451-y has no T999 section in its plan.md or plan-done.md",
        "- **D4**: NOT FOUND - T274's section in feature 451-y holds no D4",
        "- **D9**: NOT FOUND - feature 461's spec.md and its parts, plan.md and plan-done.md hold no D9",
    ] {
        assert!(cited.contains(theirs));
    }
    for wrong in [
        "THEIRS PLAN",
        "OURS ONE",
        "OURS THREE",
        "OURS FIVE",
        "OURS THIRTEEN",
    ] {
        assert!(!cited.contains(wrong));
    }
    // a task named with this feature's number is read from that task's section too, and an FR a task names stays the spec's
    let body = "461 T61's D2 and 451 T274's FR-001.\n";
    let m = build(&dir, &out, "T62", &under(&[("T62", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    let ours = "- **D2**: NOT FOUND - feature 461-x has no T61 section";
    assert!(cited.contains(ours) && !cited.contains("OURS"));
    assert!(cited.contains("<!-- feature 451 -->\n- **FR-001**: NOT FOUND"));
    // a whole id reads as the spaced one does, in a run, a label and a clause
    let body = "F451.T274's D3, D13; F451.T274-D5; D1 of F999.\n";
    let m = build(&dir, &out, "T63", &under(&[("T63", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    for theirs in ["D3. The sampler", "D13. The knobs", "D5. Started through"] {
        let want = format!("<!-- feature 451 T274 -->\n  - **{theirs}");
        assert!(cited.contains(&want), "{want}\n{cited}");
    }
    assert!(!cited.contains("OURS"), "{cited}");
}

// A task's numbered decision, `T16's Decision 3` (`Decisions 2 and 5`, `451 T16's Decision 1`), is read from that task's `**Decisions**`
// list, never its Approach checklist's same number; a spec file's entry, `data-model.md, "A repair entry"` or `data-model.md's repair
// entry`, is its heading's section, a quoted phrase no heading holds its paragraph; each not found is a NOT FOUND line; request.md's quotes
// are the request's own words, carried beside.
#[test]
fn a_task_s_numbered_decision_and_a_spec_file_s_entry_are_carried() {
    let root = repo();
    let (dir, other) = (
        root.join("specs/open/features/461-x"),
        root.join("specs/open/features/451-y"),
    );
    for d in [&dir, &other] {
        std::fs::create_dir_all(d).unwrap();
    }
    let plan = "# Plan\n\n### D7 - PLAN SEVEN\n\nx\n\n## Tasks\n\n### T16 (the queue)\n\n**Decisions** (each labeled):\n\n1. **SIXTEEN ONE.** x\n2. **SIXTEEN TWO.** x\n3. **SIXTEEN THREE.** Open is read.\n5. **SIXTEEN FIVE.** x\n\n### T16 Approach (checklist part A)\n\n3. **APPROACH THREE.** x\n\n### T17 (no list)\n\n- **Approach**: x\n";
    std::fs::write(dir.join("plan.md"), plan).unwrap();
    std::fs::write(dir.join("spec.md"), "- **FR-001**: Ours.\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(dir.join("data-model.md"), "# Data\n\n## A hand-in\n\nHAND IN.\n\n## A repair entry (`repairs.jsonl`)\n\nREPAIR BODY.\n\n### Its fields\n\nFIELDS.\n\n## The log line\n\nLOG. The earlier one's entry read as closed.\n\nNEXT.\n").unwrap();
    std::fs::write(
        other.join("plan.md"),
        "### T16 (x)\n\n**Decisions**:\n\n1. **THEIRS ONE.** x\n",
    )
    .unwrap();
    let out = scratch("out");
    let body = "Label: data-model.md, \"A repair entry\", as T16's Decision 3 states it; T16's Decisions 2 and 5; F451.T16's Decision 1; data-model.md's repair entry; data-model.md, \"the earlier one's entry\"; T16's Decision 4; T17's Decision 1; T99's Decision 1; 999 T1's Decision 1; data-model.md, \"No such words\"; data-model.md's batch entry; research.md, \"A\"; request.md, \"words\".\n";
    let m = build(&dir, &out, "T65", &under(&[("T65", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    for want in [
        "<!-- feature 461 T16, Decision 3 -->\n3. **SIXTEEN THREE.** Open is read.\n",
        "<!-- feature 461 T16, Decision 2 -->\n2. **SIXTEEN TWO.**",
        "<!-- feature 461 T16, Decision 5 -->\n5. **SIXTEEN FIVE.**",
        "<!-- feature 451 T16, Decision 1 -->\n1. **THEIRS ONE.**",
        "<!-- data-model.md, \"A repair entry\" -->\n## A repair entry (`repairs.jsonl`)\n\nREPAIR BODY.\n\n### Its fields\n\nFIELDS.\n",
        "<!-- data-model.md, \"the earlier one's entry\" -->\nLOG. The earlier one's entry read as closed.\n",
        "- **T16's Decision 4**: NOT FOUND - T16's section in feature 461-x lists no decision 4",
        "- **T17's Decision 1**: NOT FOUND - T17's section in feature 461-x lists no decision 1",
        "- **T99's Decision 1**: NOT FOUND - feature 461-x has no T99 section",
        "- **T1's Decision 1**: NOT FOUND - no feature 999 in this tree",
        "- **data-model.md, \"No such words\"**: NOT FOUND - feature 461-x's data-model.md holds no heading or paragraph with those words",
        "- **data-model.md's batch entry**: NOT FOUND - feature 461-x's data-model.md holds no heading naming a batch entry",
        "- **research.md, \"A\"**: NOT FOUND - feature 461-x has no research.md",
    ] {
        assert!(cited.contains(want), "{want}\n---\n{cited}");
    }
    assert_eq!(cited.matches("REPAIR BODY").count(), 1);
    for wrong in [
        "APPROACH THREE",
        "NEXT.",
        "HAND IN",
        "SIXTEEN ONE",
        "request.md",
    ] {
        assert!(!cited.contains(wrong), "{wrong}");
    }
}

// A clause after a task's run naming the run's own feature cuts nothing from it; a task named with no number is this feature's, read from
// its section; and a block's bare decision its task's other block defines is that section's own.
#[test]
fn a_task_s_run_keeps_its_clause_and_an_unnumbered_task_is_this_feature_s() {
    let root = repo();
    let (dir, other) = (
        root.join("specs/open/features/461-x"),
        root.join("specs/open/features/451-y"),
    );
    for d in [&dir, &other] {
        std::fs::create_dir_all(d).unwrap();
    }
    let section = "### T61 (the sampler)\n\n- **Decisions**:\n  - **D1. SECTION ONE.** x\n  - **D2. SECTION TWO.** x\n\n### T61 Approach (checklist part A)\n\n1. **The goal.** As D1 says.\n";
    let plan = format!(
        "# Plan\n\n### D1 - PLAN ONE\n\nx\n\n### D5 - PLAN FIVE\n\nx\n\n## Tasks\n\n{section}"
    );
    std::fs::write(dir.join("plan.md"), plan).unwrap();
    std::fs::write(dir.join("spec.md"), "- **FR-001**: Ours.\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(other.join("plan.md"), "**D5 - THEIRS PLAN FIVE.** x\n\n### T274 (x)\n\n  - **D3. THEIRS THREE.** x\n  - **D5. THEIRS FIVE.** x\n").unwrap();
    let out = scratch("out");
    let body = "451 T274's D3, D13 and D5 from 451's plan-done.md; T61's D2 and FR-001.\n";
    let m = build(&dir, &out, "T68", &under(&[("T68", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    for want in [
        "<!-- feature 451 T274 -->\n  - **D3. THEIRS THREE.**",
        "<!-- feature 451 T274 -->\n  - **D5. THEIRS FIVE.**",
        "<!-- feature 451 T274 -->\n- **D13**: NOT FOUND - T274's section in feature 451-y holds no D13",
        "<!-- feature 461 T61 -->\n  - **D2. SECTION TWO.**",
        "- **FR-001**: Ours.",
    ] {
        assert!(cited.contains(want));
    }
    assert!(!cited.contains("PLAN FIVE") && !cited.contains("<!-- feature 451 -->"));
    // the Approach block alone: its bare D1 is the section's, which its other block defines
    let approach = &section[section.find("### T61 Approach").unwrap()..];
    let key = "### T61 Approach (checklist part A)";
    let m = build(&dir, &out, "T61", &under(&[(key, approach)]), &[], "h").unwrap();
    assert!(!read(m.parent().unwrap(), "spec-cited.md").contains("PLAN ONE"));
}

// A template's placeholder quote, `data-model.md, "<words>"`, names no entry and writes no NOT FOUND line; a real quote beside it is still
// read.
#[test]
fn a_placeholder_quote_is_no_citation() {
    let root = repo();
    let dir = root.join("specs/open/features/461-x");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("plan.md"), "# Plan\n").unwrap();
    std::fs::write(dir.join("spec.md"), "- **FR-001**: Ours.\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(
        dir.join("data-model.md"),
        "# Data\n\n## Recovery\n\nRECOVER.\n",
    )
    .unwrap();
    let out = scratch("out");
    let body = "The forms: `data-model.md, \"<words>\"` and data-model.md, \"Recovery\".\n";
    let m = build(&dir, &out, "T71", &under(&[("T71", body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(cited.contains("<!-- data-model.md, \"Recovery\" -->\n## Recovery\n\nRECOVER.\n"));
    assert!(!cited.contains("<words>"));
}

// Another task's labeled decision, `T259-D1` (or `451 T274-D2`), is that task's section's, read as `T259's D1` is; the block's own task's
// label, `T269-D1`, is the block's and carries nothing.
#[test]
fn another_task_s_labeled_decision_is_that_task_s() {
    let root = repo();
    let (dir, other) = (
        root.join("specs/open/features/461-x"),
        root.join("specs/open/features/451-y"),
    );
    for d in [&dir, &other] {
        std::fs::create_dir_all(d).unwrap();
    }
    let plan = "# Plan\n\n### D1 - PLAN ONE\n\nx\n\n### D3 - PLAN THREE\n\nx\n\n## Tasks\n\n### T259 (detectors)\n\n- **Decisions**:\n  - **T259-D1. Paths and names.** Never prose.\n  - **T259-D3. New by name.** Base against head.\n\n### T269 (the callee)\n\n- **T269-D1. OWN ONE.** x\n";
    std::fs::write(dir.join("plan.md"), plan).unwrap();
    std::fs::write(dir.join("spec.md"), "- **FR-001**: Ours.\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(
        other.join("plan.md"),
        "### T274 (x)\n\n  - **T274-D2. THEIRS TWO.** x\n",
    )
    .unwrap();
    let out = scratch("out");
    let body = "### T269 Approach (checklist part A)\n\n2. **The constraints.** T259-D1: detectors read paths and names. The shape of T259-D3; T269-D1 holds; 451 T274-D2; T259-D9.\n";
    let key = "### T269 Approach (checklist part A)";
    let m = build(&dir, &out, "T269", &under(&[(key, body)]), &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    for want in [
        "<!-- feature 461 T259 -->\n  - **T259-D1. Paths and names.** Never prose.",
        "<!-- feature 461 T259 -->\n  - **T259-D3. New by name.**",
        "<!-- feature 451 T274 -->\n  - **T274-D2. THEIRS TWO.**",
        "<!-- feature 461 T259 -->\n- **D9**: NOT FOUND - T259's section in feature 461-x holds no D9",
    ] {
        assert!(cited.contains(want), "{want}\n---\n{cited}");
    }
    for wrong in ["PLAN ONE", "PLAN THREE", "OWN ONE"] {
        assert!(!cited.contains(wrong), "{wrong}\n---\n{cited}");
    }
}

// A decision cited with a task's old reference (`300 T9's D3`, the map moving it to 451 T300) is read from the section where the task
// stands now, its old feature's directory gone.
#[test]
fn a_decision_cited_by_a_moved_task_s_old_reference_is_read_where_it_stands_now() {
    let root = repo();
    let at = root.join("specs/open/features");
    let (dir, other) = (at.join("461-x"), at.join("451-y"));
    for d in [&dir, &other] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(dir.join("plan.md"), "# Plan\n").unwrap();
    std::fs::write(dir.join("spec.md"), "## Requirements\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    std::fs::write(other.join("plan.md"), "# Plan\n\n### T300 (moved)\n\n- **D3. Moved here.** x\n\n- **Decisions**:\n\n1. **MOVED ONE.** y\n").unwrap();
    std::fs::write(
        root.join(karo_records::features::moved::MAP),
        "300 T9\t451 T300\t2026-12-17\n",
    )
    .unwrap();
    let out = scratch("out-moved");
    let body = "### T61 (x)\n\n2. **The constraints.** 300 T9's D3; 300 T9's Decision 1.\n";
    let m = build(
        &dir,
        &out,
        "T61",
        &under(&[("### T61 (x)", body)]),
        &[],
        "h",
    )
    .unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    let moved = "<!-- feature 300 T9 -->\n- **D3. Moved here.**";
    assert!(cited.contains(moved), "{cited}");
    assert!(cited.contains("1. **MOVED ONE.**"), "{cited}");
    assert!(!cited.contains("NOT FOUND"), "{cited}");
}

// A requirement that stands in a part of the spec is carried whole, of this feature and of another one, where the reviewer of 503 T59 was
// told NOT FOUND; one with a line in `spec.md` and its text in the part is the part's; the index names the rest of the parts; and an
// amendment that stands in a part trims the request.
#[test]
fn a_requirement_in_a_part_of_the_spec_is_carried() {
    let root = repo();
    let (dir, other) = (
        root.join("specs/open/features/999-x"),
        root.join("specs/open/features/503-y"),
    );
    for (d, spec, part) in [
        (
            &dir,
            "## Requirements\n\n- **FR-011**: the figures.\n",
            "# Part 2\n\n- **FR-011** (US3): Three things are written down.\n- **FR-012**: Unnamed.\n\n### Amendment 2 - b\n\n- **FR-013**: Of the part.\n",
        ),
        (&other, "# Spec\n", "# Part 2\n\n**FR-002 - Kept.** Nothing is lost.\n"),
    ] {
        std::fs::create_dir_all(d.join("spec")).unwrap();
        std::fs::write(d.join("spec.md"), spec).unwrap();
        std::fs::write(d.join("spec/02-order.md"), part).unwrap();
    }
    let request = "> original\n\n## Amendment 1 (a)\n\n> one\n\n## Amendment 2 (b)\n\n> two\n";
    std::fs::write(dir.join("request.md"), request).unwrap();
    let out = scratch("out");
    let bundle = |body: &str| {
        let m = build(&dir, &out, "T08", &under(&[("T08", body)]), &[], "h").unwrap();
        m.parent().unwrap().to_owned()
    };
    let at = bundle("FR-011, FR-013 and 503 FR-002.\n");
    let cited = read(&at, "spec-cited.md");
    for text in [
        "- **FR-011** (US3): Three things are written down.",
        "- **FR-013**: Of the part.",
        "<!-- feature 503 -->\n**FR-002 - Kept.** Nothing is lost.",
    ] {
        assert!(cited.contains(text), "{text}\n{cited}");
    }
    assert!(!cited.contains("NOT FOUND") && !cited.contains("the figures."));
    let index = read(&at, "spec-index.md");
    assert!(index.contains("FR-012") && !index.contains("FR-011"));
    assert!(!read(&bundle("FR-013.\n"), "request.md").contains("> one"));
}

// A standalone task's decision is read from its own file, open or closed, whether a standalone task or a feature cites it and whatever
// form names it. Catches the key cut from the home's name, `sta`, which told S1752's reviewer that S1711's D12b was NOT FOUND.
#[test]
fn a_standalone_task_s_decision_is_read_from_its_own_file() {
    let root = repo();
    let home = root.join("specs/open/standalone-tasks");
    let closed = root.join("specs/closed/standalone-tasks");
    let feature = root.join("specs/open/features/451-y");
    for d in [&home, &closed, &feature.join("tasks/closed")] {
        std::fs::create_dir_all(d).unwrap();
    }
    let file = |at: &Path, id: &str, text: &str| {
        let whole = format!("---\nid: {id}\ntitle: a bath\ntype: Review\n---\n\n{text}");
        std::fs::write(at.join(format!("{id}.md")), whole).unwrap();
    };
    let decisions =
        "- **D3. The well stays.** x\n\n- **Decisions**:\n\n1. **The roof is thatch.** y\n";
    file(&closed, "S11", &format!("### S11 (a bath)\n\n{decisions}\n## Rulings\n\nThe finding left (D12b) stands.\nAnother line.\n"));
    file(&home, "S12", "### S12 (a well)\n\n- **D4. Of S12.** z\n");
    file(&home, "S13", "Why.\n");
    file(
        &feature.join("tasks/closed"),
        "F451.T60",
        "### T60 (a gate)\n\n- **D5. The gate is barred.** w\n",
    );
    std::fs::write(feature.join("plan.md"), "# Plan\n").unwrap();
    std::fs::write(feature.join("request.md"), "> words\n").unwrap();
    let body = "S11's D3, S11-D3, S11's D12b, S11's D9, S11's Decision 1, S11's Decision 7, S12-D4, S99's D1, T9's D2, T9's Decision 2; 451 T60's D5.\n";
    let out = scratch("out-standalone");
    for (dir, own) in [(&home, "S2"), (&feature, "T61")] {
        let block = format!("### {own} (x)\n\n2. **The constraints.** {body}");
        let m = build(dir, &out, own, &under(&[(own, &block)]), &[], "h").unwrap();
        let cited = read(m.parent().unwrap(), "spec-cited.md");
        for text in [
            "<!-- S11 -->\n- **D3. The well stays.**",
            "<!-- S11 -->\n- **D12b**: S11's section writes no decision of that id; its lines that name it:\n\nThe finding left (D12b) stands.\n",
            "- **D9**: NOT FOUND - S11's section holds no D9;",
            "<!-- S11, Decision 1 -->\n1. **The roof is thatch.**",
            "NOT FOUND - S11's section lists no decision 7;",
            "<!-- S12 -->\n- **D4. Of S12.**",
            "- **D1**: NOT FOUND - no standalone task S99 has a section",
            "<!-- feature 451 T60 -->\n- **D5. The gate is barred.**",
        ] {
            assert!(cited.contains(text), "{own}: {text}\n{cited}");
        }
        let astray = cited.contains("Another line") || cited.contains("`sta`");
        assert!(!astray, "{cited}");
        assert_eq!(cited.matches("The well stays").count(), 1, "{cited}");
        // a task named with no number is the reviewed feature's, and the standalone tasks have no such task
        let bare = if own == "S2" {
            "no standalone task T9 has"
        } else {
            "feature 451-y has no T9 section"
        };
        assert_eq!(cited.matches(bare).count(), 2, "{cited}");
    }
}

// Catches a cited decision reported as not found where its task became a standalone one, its section in the task's own file.
#[test]
fn a_decision_cited_by_a_task_now_standalone_is_read_from_its_file() {
    let root = repo();
    let dir = root.join("specs/open/features/461-x");
    let alone = root.join("specs/open/standalone-tasks");
    for d in [&dir, &alone] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(dir.join("plan.md"), "# Plan\n").unwrap();
    std::fs::write(dir.join("spec.md"), "## Requirements\n").unwrap();
    std::fs::write(dir.join("request.md"), "> words\n").unwrap();
    let task = "---\nid: S7\ntitle: x\ntype: Lane\n---\n\n### S7 (moved)\n\n- **D3. Moved here.** x\n\n- **Decisions**:\n\n1. **MOVED ONE.** y\n";
    std::fs::write(alone.join("S7.md"), task).unwrap();
    let map = root.join(karo_records::features::moved::MAP);
    std::fs::write(map, "300 T9\tS7\t2026-12-25\n").unwrap();
    let body = "### T61 (x)\n\n2. **The constraints.** 300 T9's D3; 300 T9's Decision 1.\n";
    let sections = under(&[("### T61 (x)", body)]);
    let out = scratch("out-alone");
    let m = build(&dir, &out, "T61", &sections, &[], "h").unwrap();
    let cited = read(m.parent().unwrap(), "spec-cited.md");
    assert!(cited.contains("- **D3. Moved here.**"), "{cited}");
    assert!(cited.contains("<!-- S7, Decision 1 -->"), "{cited}");
    assert!(!cited.contains("NOT FOUND"), "{cited}");
}
