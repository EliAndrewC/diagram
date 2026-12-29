// `karo-gate plan section <feature> <task[,task]> [--cited]` prints exactly a task's plan sections and no other task's, so that a builder
// reads its own sections and not the whole plan.

use super::super::sections::parses;
use super::super::show::cited;
use super::{feature_at, git, repo, run, write_json};
use karo_gate_core::ci::fixtures::task_files;

const PLAN: &str = "# plan\n\n**D1 - a decision.**\n\n## Tasks\n\n### T05 (the bath)\n\n- the bath, beside T06, 451 T08 and 449 T92; T11 and T99 too\n\n### T05 Approach (checklist part A)\n\n1. **The goal.** a bath\n\n### T06 (the wells, left by T05)\n\n- a well, by T11 and 449\n  T92\n\n### T07, T08 Approach (checklist part A)\n\n1. **Shared.** both\n\n### T08 (its own)\n\n- eight\n\n### T09 (mentions T10 only)\n\n- nine\n\n### T92 (this feature's own T92)\n\n- not 449's\n\n### T05 part B (2026-11-27T07:20Z)\n\n- the bath again\n";
const DONE: &str = "# the plan's finished sections\n\n<!-- plan-archive: archived 2026-11-20 -->\n### T11 (archived)\n\n- eleven\n<!-- plan-archive: archived 2026-11-21 -->\n";

fn shown(words: &[&str]) -> (i32, String, String) {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "451-x");
    std::fs::write(dir.join("plan-done.md"), DONE).unwrap();
    let mut all = vec!["section", "451"];
    all.extend_from_slice(words);
    let got = run(&root, &all);
    (got.code, got.stdout, got.stderr)
}

#[test]
fn a_task_s_sections_and_no_other_task_s() {
    let before = parses();
    let (code, out, _) = shown(&["T05"]);
    assert_eq!(code, 0);
    assert!(
        out.starts_with("==> T05 (plan.md)\n### T05 (the bath)\n"),
        "{out}"
    );
    assert!(out.contains("### T05 Approach (checklist part A)"));
    assert!(out.contains("### T05 part B (2026-11-27T07:20Z)"));
    for other in [
        "### T06", "### T07", "### T08", "### T09", "### T92", "## Tasks", "D1",
    ] {
        assert!(!out.contains(other), "{other} in {out}");
    }
    // the archive is read only for a task the live plan has no section of
    assert_eq!(parses() - before, 1);
    // a bare number is the task's id
    assert_eq!(shown(&["92"]).1, shown(&["T92"]).1);
    assert!(shown(&["92"]).1.starts_with("==> T92 (plan.md)\n"));
}

#[test]
fn a_bundle_s_heading_is_each_of_its_tasks_and_printed_once() {
    let (_, alone, _) = shown(&["T08"]);
    assert!(alone.contains("### T07, T08 Approach") && alone.contains("### T08 (its own)"));
    let (_, both, _) = shown(&["T07,T08"]);
    assert_eq!(both.matches("### T07, T08 Approach").count(), 1);
    assert!(both.contains("==> T07 (plan.md)\n### T07, T08 Approach"));
    assert!(both.contains("==> T08 (plan.md)\n### T08 (its own)"));
    let (_, turned, _) = shown(&["T08, T07"]);
    assert_eq!(turned.matches("### T07, T08 Approach").count(), 1);
    assert!(
        turned.ends_with("==> T07 (plan.md): its sections are printed above\n"),
        "{turned}"
    );
}

#[test]
fn an_archived_task_from_plan_done_and_a_missing_one_in_a_line() {
    let before = parses();
    let (code, out, _) = shown(&["T11"]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "==> T11 (plan-done.md)\n### T11 (archived)\n\n- eleven\n"
    );
    assert_eq!(parses() - before, 2);
    // a task only another task's heading names has no section of its own: T09's is never printed for it
    let (_, out, _) = shown(&["T10"]);
    assert_eq!(
        out,
        "T10: no section of its own in plan.md or plan-done.md\n"
    );
}

#[test]
fn cited_adds_the_sections_named_one_level_and_nothing_else() {
    let (code, out, _) = shown(&["T05", "--cited"]);
    assert_eq!(code, 0);
    assert!(out.contains("==> T06 (plan.md, cited by T05)\n### T06 (the wells"));
    assert!(out.contains("==> T08 (plan.md, cited by T05)\n### T07, T08 Approach"));
    assert!(out.contains("==> T11 (plan-done.md, cited by T05)\n### T11 (archived)"));
    // another feature's T92 is not this one's, and one level only: T06 names T05, T09 is named by no printed section
    assert!(!out.contains("### T92") && !out.contains("### T09"));
    assert_eq!(out.matches("### T05 (the bath)").count(), 1);
    assert!(
        out.ends_with("cited with no section of its own: T99\n"),
        "{out}"
    );
}

#[test]
fn cited_over_several_tasks_prints_each_once_under_its_first_naming_task() {
    let (_, out, _) = shown(&["T05,T06", "--cited"]);
    assert_eq!(out.matches("### T11 (archived)").count(), 1);
    assert!(out.contains("==> T11 (plan-done.md, cited by T05)"));
    // the requested tasks are never cited, though each names the other; a wrapped "449\n  T92" is 449's
    assert!(!out.contains("==> T05 (plan.md, cited") && !out.contains("==> T06 (plan.md, cited"));
    assert!(!out.contains("### T92"));
    let (_, alone, _) = shown(&["T06", "--cited"]);
    assert!(alone.contains("==> T05 (plan.md, cited by T06)") && !alone.contains("### T92"));
}

#[test]
fn a_bad_feature_or_word_is_refused_with_the_usage() {
    let (code, _, err) = shown(&["T05", "--all"]);
    assert_eq!(code, 2);
    assert!(err.contains("section <feature> <task[,task]> [--cited]"));
    let root = repo();
    assert_eq!(run(&root, &["section", "999", "T05"]).code, 2);
    // no plan.md and no task's file, so no section can stand anywhere
    std::fs::create_dir_all(root.join("specs/open/features/452-y")).unwrap();
    let (code, err) = {
        let got = run(&root, &["section", "452", "T05"]);
        (got.code, got.stderr)
    };
    assert_eq!(code, 2);
    assert!(err.contains("no single feature 452 with a plan.md"));
}

#[test]
fn another_feature_s_number_carries_across_a_list_of_its_ids() {
    // in "449 T92, T93" the T93 is 449's too, and a list ends at a `;` or at any word but "and" and "or"
    let text = "by 449 T92, T93 and T94,\n  T95; T96, also 451 T97 or T98 - T99 then T100";
    let skip = ["T100".to_owned()];
    assert_eq!(cited(text, "451", &skip), ["T96", "T97", "T98", "T99"]);
}

// After `plan split`, an archived task's sections print as they did from the flat plan-done.md, read from its part alone; a second split
// folds a tail in; a split that cannot write names the file.
// Asserts PLAN_READ_BY_SECTION.part_by_index.
#[test]
fn a_split_archive_prints_an_archived_task_as_the_flat_file_did() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "451-x");
    std::fs::write(dir.join("plan-done.md"), DONE).unwrap();
    let flat = run(&root, &["section", "451", "T11,T05"]).stdout;
    let split = run(&root, &["split", "451"]);
    assert_eq!(split.code, 0, "{}", split.stderr);
    assert!(
        split.stdout.starts_with("split: 1 part(s) written under "),
        "{}",
        split.stdout
    );
    assert!(!dir.join("plan-done.md").exists() && dir.join("archive/INDEX.md").is_file());
    assert_eq!(run(&root, &["section", "451", "T11,T05"]).stdout, flat);
    // the tail a later tick writes is read beside the parts, then folded by the next split
    std::fs::write(dir.join("plan-done.md"), "### T12 (late)\n\n- twelve\n").unwrap();
    assert!(run(&root, &["section", "451", "T12"])
        .stdout
        .contains("- twelve"));
    assert!(run(&root, &["split", "451"])
        .stdout
        .starts_with("split: 1 part(s)"));
    assert!(run(&root, &["section", "451", "T12"])
        .stdout
        .contains("- twelve"));
    std::fs::write(dir.join("plan-done.md"), "### T13 (later)\n").unwrap();
    std::fs::remove_dir_all(dir.join("archive/plan-done")).unwrap();
    std::fs::write(
        dir.join("archive/plan-done"),
        "a file where the directory goes",
    )
    .unwrap();
    let refused = run(&root, &["split", "451"]);
    assert_eq!(refused.code, 1);
    assert!(
        refused.stderr.starts_with("split: ") && refused.stderr.contains("archive/plan-done"),
        "{}",
        refused.stderr
    );
}

// A plan decision's id (`D21`) prints that decision's section - its heading to the next heading of its level or above, from plan.md, else
// plan-done.md - so that a builder whose brief names a decision can print it without searching the plan.
#[test]
fn a_decision_id_prints_its_section_from_the_plan_or_its_archive() {
    let plan = "# plan\n\n**D1 - a bold decision.** one\nstill one\n\n**D2 - another.** two\n\n## Design decisions\n\n### D3 - a heading decision\n\n**Decision.** three\n\n#### D3's detail\n\n- deep\n\n### D3a - not D3\n\n- three a\n\n## Tasks\n\n### T05 (D3's task)\n\n- five\n";
    let done = "# the plan's finished sections\n\n<!-- plan-archive: archived 2026-11-20 -->\n### T11 (archived)\n\n- eleven\n\n### D21 - an archived decision\n\n- twenty-one\n<!-- plan-archive: archived 2026-11-21 -->\n";
    let root = repo();
    let dir = feature_at(&root, Some(plan), None, "461-x");
    std::fs::write(dir.join("plan-done.md"), done).unwrap();
    let show = |t: &str| run(&root, &["section", "461", t]).stdout;
    assert_eq!(
        show("D3"),
        "==> D3 (plan.md)\n### D3 - a heading decision\n\n**Decision.** three\n\n#### D3's detail\n\n- deep\n\n"
    );
    assert_eq!(
        show("D3a"),
        "==> D3a (plan.md)\n### D3a - not D3\n\n- three a\n\n"
    );
    assert_eq!(
        show("D21"),
        "==> D21 (plan-done.md)\n### D21 - an archived decision\n\n- twenty-one\n"
    );
    assert_eq!(
        show("D1"),
        "==> D1 (plan.md)\n**D1 - a bold decision.** one\nstill one\n\n"
    );
    assert_eq!(show("D2"), "==> D2 (plan.md)\n**D2 - another.** two\n\n");
    assert_eq!(
        show("D9"),
        "D9: no decision of that id in plan.md or plan-done.md\n"
    );
    // beside a task, and a decision's section cites tasks one level
    let both = run(&root, &["section", "461", "T05,D3", "--cited"]).stdout;
    assert!(
        both.starts_with("==> T05 (plan.md)\n") && both.contains("==> D3 (plan.md)\n"),
        "{both}"
    );
    // a split archive: a decision rides in a task's part, so it is read from the whole archive
    assert_eq!(run(&root, &["split", "461"]).code, 0);
    assert!(show("D21").starts_with("==> D21 (plan-done.md)\n### D21 - an archived decision\n"));
}

// A decision written as a bullet (`- **D5 <title>.** ...`) prints from its line to the next bullet decision or heading, and `--cited` adds
// the decisions a task's section names, as it adds the tasks; another feature's `449 D2` is not this plan's.
#[test]
fn a_bullet_decision_prints_its_section_and_is_cited() {
    let plan = "# plan\n\n## Decisions\n\n- **D1 Where the notes live.** one\n  still one\n- a plain bullet, still D1's\n  - **D2**: a nested list, not a decision\n- **D10 - not D1.** ten\n- **D4, the grounds.** four\n\n**D6 - a bold decision.** six\n- **D7** seven\n\n## Tasks\n\n### T05 (the bath)\n\n- by D1 and D6, after T06; 449 D10, D7 and 451 D9\n\n### T06 (the wells)\n\n- six\n";
    let root = repo();
    feature_at(&root, Some(plan), None, "451-x");
    let show = |t: &str| run(&root, &["section", "451", t]).stdout;
    assert_eq!(
        show("D1"),
        "==> D1 (plan.md)\n- **D1 Where the notes live.** one\n  still one\n- a plain bullet, still D1's\n  - **D2**: a nested list, not a decision\n"
    );
    assert_eq!(show("D10"), "==> D10 (plan.md)\n- **D10 - not D1.** ten\n");
    assert_eq!(
        show("D4"),
        "==> D4 (plan.md)\n- **D4, the grounds.** four\n\n"
    );
    // a bold decision ends at a bullet decision, and a bullet one at a heading
    assert_eq!(
        show("D6"),
        "==> D6 (plan.md)\n**D6 - a bold decision.** six\n"
    );
    assert_eq!(show("D7"), "==> D7 (plan.md)\n- **D7** seven\n\n");
    assert_eq!(
        show("D2"),
        "D2: no decision of that id in plan.md or plan-done.md\n"
    );
    let cited = run(&root, &["section", "451", "T05", "--cited"]).stdout;
    assert!(
        cited.contains("==> D1 (plan.md, cited by T05)\n- **D1 Where the notes live.**"),
        "{cited}"
    );
    assert!(
        cited.contains("==> D6 (plan.md, cited by T05)\n**D6 - a bold decision.**"),
        "{cited}"
    );
    assert!(
        cited.contains("==> T06 (plan.md, cited by T05)\n"),
        "{cited}"
    );
    assert!(
        !cited.contains("==> D10") && !cited.contains("==> D7"),
        "{cited}"
    );
    assert!(
        cited.ends_with("cited with no section of its own: D9\n"),
        "{cited}"
    );
}

// A heading's text prints that heading's section - to the next heading of its level or above, from plan.md, else plan-done.md - so a
// builder of a plan's `### Step <n>` unit, which no task heading opens, reads it here. Its first words match, case aside, and never a
// longer number.
#[test]
fn a_heading_s_text_prints_its_section() {
    let plan = "# plan\n\n## The steps\n\nin order\n\n### Step 1 - the baseline\n\n- one, by T05\n\n### Step 2 - the resolver (D3)\n\n- two\n\n#### Step 2's detail\n\n- deep\n\n### Step 20 - not two\n\n- twenty\n\n## Tasks\n\n### T05 (five)\n\n- five\n";
    let done = "# the plan's finished sections\n\n<!-- plan-archive: archived 2026-11-20 -->\n### Step 0 - archived\n\n- zero\n<!-- plan-archive: archived 2026-11-21 -->\n";
    let root = repo();
    let dir = feature_at(&root, Some(plan), None, "463-x");
    std::fs::write(dir.join("plan-done.md"), done).unwrap();
    let show = |t: &str| run(&root, &["section", "463", t]).stdout;
    assert_eq!(
        show("Step 2"),
        "==> Step 2 (plan.md)\n### Step 2 - the resolver (D3)\n\n- two\n\n#### Step 2's detail\n\n- deep\n\n"
    );
    assert_eq!(
        show("step 2 - the resolver"),
        show("Step 2").replace("==> Step 2", "==> step 2 - the resolver")
    );
    assert_eq!(
        show("Step 20"),
        "==> Step 20 (plan.md)\n### Step 20 - not two\n\n- twenty\n\n"
    );
    assert!(show("The steps")
        .starts_with("==> The steps (plan.md)\n## The steps\n\nin order\n\n### Step 1"));
    assert!(!show("The steps").contains("## Tasks"));
    assert_eq!(
        show("Step 0"),
        "==> Step 0 (plan-done.md)\n### Step 0 - archived\n\n- zero\n"
    );
    assert_eq!(
        show("Step 3"),
        "Step 3: no heading that opens so in plan.md or plan-done.md\n"
    );
    // --cited adds the sections it names by task id
    let cited = run(&root, &["section", "463", "Step 1", "--cited"]).stdout;
    assert!(
        cited.contains("==> T05 (plan.md, cited by Step 1)\n### T05 (five)"),
        "{cited}"
    );
}

// A task whose plan holds only the unfilled stub `make task-add` wrote has no plan section: one plain line says so, so that the stub's
// placeholders are not read as its section, and the stub follows, each line under its number in the file that holds it, plan.md or a part.
// A filled-in block beside a stub's is a section, printed whole.
#[test]
fn a_task_with_only_its_unfilled_stub_has_no_plan_section() {
    let mut plan = format!(
        "{PLAN}\n{}",
        super::super::template::stubs("T12")[0].clone()
    );
    let root = repo();
    let dir = feature_at(&root, Some(&plan), None, "451-x");
    let out = run(&root, &["section", "451", "T12"]).stdout;
    let stub = super::super::template::stubs("T12")[0].clone();
    let first = PLAN.lines().count() + 2;
    let lines: Vec<&str> = stub.trim_end().lines().collect();
    let numbered = |first: usize| -> String {
        let of = |(n, l): (usize, &&str)| format!("{}\t{l}\n", first + n);
        lines.iter().enumerate().map(of).collect()
    };
    assert_eq!(
        out,
        format!(
            "T12: no plan section for T12 (plan.md holds only its unfilled stub; the task line is the brief)\nT12: {}\n==> its stub, specs/open/features/451-x/plan.md:{first} (to fill it: Read that file with offset={first} limit={}, then Edit)\n{}",
            super::super::lint::ONCE,
            lines.len(),
            numbered(first)
        )
    );
    // the other tasks of a line still print
    let both = run(&root, &["section", "451", "T12,T08"]).stdout;
    assert!(both.starts_with("T12: no plan section for T12"), "{both}");
    assert!(both.contains("==> T08 (plan.md)\n"), "{both}");
    // in a rolled-over part, the part is named
    let parts = format!(
        "# plan\n\n{}\n- `plan/01-t12.md`\n{}\n",
        karo_records::features::archive::plan_parts::MARK,
        karo_records::features::archive::plan_parts::END
    );
    std::fs::write(dir.join("plan.md"), parts).unwrap();
    std::fs::create_dir_all(dir.join("plan")).unwrap();
    let part = format!("<!-- Part 1 -->\n\n{stub}");
    std::fs::write(dir.join("plan/01-t12.md"), part).unwrap();
    let rolled = run(&root, &["section", "451", "T12"]).stdout;
    assert!(
        rolled.contains("specs/open/features/451-x/plan/01-t12.md:3 ("),
        "{rolled}"
    );
    assert!(rolled.ends_with(&numbered(3)), "{rolled}");
    // the file to Read is named where it stands, in the new layout too
    let moved = root.join("specs/open/features/451-x");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(&dir, &moved).unwrap();
    let there = run(&root, &["section", "451", "T12"]).stdout;
    assert!(
        there.contains("==> its stub, specs/open/features/451-x/plan/01-t12.md:3 ("),
        "{there}"
    );
    std::fs::rename(&moved, &dir).unwrap();
    // a stub with one block filled is a section
    plan = plan.replacen(
        "<what changes, where, and how it was measured",
        "the build lock, measured",
        1,
    );
    std::fs::write(dir.join("plan.md"), &plan).unwrap();
    let out = run(&root, &["section", "451", "T12"]).stdout;
    assert!(out.starts_with("==> T12 (plan.md)\n### T12 ("), "{out}");
}

// A task's findings `make task-add FOLD_INTO=` wrote under its open box are printed with its section, so its builder builds them; another
// task's are not.
#[test]
fn a_task_s_folded_findings_print_with_its_section() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "451-x");
    let tasks = super::TASKS.replace(
        "- [ ] T02 build it\n",
        "- [ ] T02 build it\n      folded in: a quote drops its mark\n",
    );
    task_files(&dir, tasks);
    let out = run(&root, &["section", "451", "T02,T05"]).stdout;
    let line = "T02: folded in under its box, build it with the task: a quote drops its mark\n";
    assert!(out.contains(line), "{out}");
    assert_eq!(out.matches("folded in under").count(), 1, "{out}");
}

// A standalone task's section is read from its own file, though its home holds no plan.md; an id with no file has none.
#[test]
fn a_standalone_task_s_section_is_its_file_s() {
    let root = repo();
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let own = "---\nid: S2\ntitle: the bath\ntype: Lane\n---\n\nWhy.\n\n### S2 Approach (checklist part A)\n\n1. **The goal.** a bath\n";
    std::fs::write(home.join("S2.md"), own).unwrap();
    std::fs::write(home.join("S3.md"), own.replace("S2", "S3")).unwrap();
    let got = run(&root, &["section", "standalone", "S2"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.contains("### S2 (the bath)"), "{}", got.stdout);
    assert!(got.stdout.contains("### S2 Approach"), "{}", got.stdout);
    assert!(!got.stdout.contains("S3"), "{}", got.stdout);
    // an unfilled stub is shown where it stands, in that file
    let stub = super::super::template::stubs("S3")[0].clone();
    let text = format!("---\nid: S3\ntitle: the gate\ntype: Hook\n---\n\n{stub}");
    std::fs::write(home.join("S3.md"), text).unwrap();
    let unfilled = run(&root, &["section", "standalone", "S3"]).stdout;
    let place = "==> its stub, specs/open/standalone-tasks/S3.md:7 (";
    assert!(unfilled.contains(place), "{unfilled}");
    // no other task's file is read for it, unless it is to follow what the section cites
    let beside = format!(
        "{}\n### S2 part B\n\n- written beside\n",
        own.replace("S2", "S4")
    );
    std::fs::write(home.join("S4.md"), beside).unwrap();
    let two = run(&root, &["section", "standalone", "S2,S3"]).stdout;
    assert!(two.contains("### S2 (the bath)") && two.contains(place));
    assert!(!two.contains("written beside"), "{two}");
    let cited = run(&root, &["section", "standalone", "S2", "--cited"]).stdout;
    assert!(cited.contains("written beside"), "{cited}");
    let none = run(&root, &["section", "standalone", "S9"]);
    assert!(!none.stdout.contains("### S"), "{}", none.stdout);
}

// Catches a plan verb that asks the standalone tasks' home for a file it has not (plan.md, tasks.md, request.md): S2's section is bundled
// by `decide` and by `delta` with its own file's words as the request, and its verdict is recorded beside the files for S2 alone.
#[test]
fn a_standalone_task_s_review_is_asked_and_recorded_at_its_home() {
    let root = repo();
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let own = |id: &str, asked: &str, section: &str| {
        let text = format!("---\nid: {id}\ntitle: {id}'s bath\ntype: Lane\nkind: local/tooling\nrule: none: a bath alone\n---\n\n{asked}\n\n### {id} ({id}'s bath)\n\n- **Approach**: {section}\n");
        std::fs::write(home.join(format!("{id}.md")), text).unwrap();
    };
    let words = "The GM: \"the bath should stand where the old well is\".";
    let quoting =
        "the bath moves, since the GM said \"the bath should stand where the old well is\". It serves FR-002.";
    own("S2", "The bath is far off.", quoting);
    own("S3", words, "another bath.");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S2, S3: filed"]);
    // the GM's words are looked for in S2's own file above its section, and S3's are not S2's
    let decide = || run(&root, &["decide", "standalone", "S2"]);
    let unheld = decide();
    assert_eq!(unheld.code, 2, "{}", unheld.stdout);
    let to = "a standalone task's: to its file, above its section";
    assert!(unheld.stderr.contains(to), "{}", unheld.stderr);
    own("S2", words, quoting);
    let decided = decide();
    assert_eq!(decided.code, 0, "{}", decided.stderr);
    let bundles = root.join("bundles");
    let bundled = |file: &str| {
        let dirs = std::fs::read_dir(&bundles).unwrap().flatten();
        dirs.map(|d| std::fs::read_to_string(d.path().join(file)).unwrap())
            .collect::<String>()
    };
    let request = bundled("request.md");
    assert!(request.contains("What was asked is the task's own file"));
    assert!(request.contains(&format!("## S2: S2's bath\n\n{words}\n")));
    assert!(!request.contains("S3") && !request.contains("Approach"));
    assert!(bundled("blocks.md").contains("the bath moves"));
    // an id found nowhere names the home whole, which has no number
    let cited = bundled("spec-cited.md");
    assert!(cited.contains("**FR-002**: NOT FOUND - feature standalone-tasks's spec.md"));
    // `delta` bundles both sections until a verdict stands, S3's alone after S2's CLEAR
    let delta = || run(&root, &["delta", "standalone"]);
    let both = delta();
    assert!(both.stdout.contains("-blocks-S2-S3-"), "{}", both.stdout);
    let sha = run(&root, &["section-sha", "standalone", "S2"]).stdout;
    let found = serde_json::json!([{"task": "S2", "rule": "none: a bath of the test", "searched": ["bath"], "attempts": []}]);
    let verdict =
        serde_json::json!({"section_sha256": sha.trim(), "decisions": [], "process_rule": found});
    let src = write_json(&root, "v.json", &verdict);
    let verb = ["record-task", "standalone", "S2", &src];
    let recorded = run(&root, &[&verb[..], &["--as", "spec-fidelity"]].concat());
    let said = "CLEAR recorded for standalone-tasks S2";
    assert!(recorded.stdout.contains(said), "{}", recorded.stderr);
    let text = std::fs::read_to_string(karo_records::features::review_record::path(&home)).unwrap();
    let record: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(record["tasks"]["S2"]["verdict"], "CLEAR");
    assert!(record["tasks"].get("S3").is_none(), "{text}");
    let left = delta();
    assert!(left.stdout.contains("-blocks-S3-"), "{}", left.stdout);
}

// Catches a builder refused for the faults of a section that is another builder's: every standalone task's stands in one home, so S3's
// unheld quotation, stamp ahead of the clock and missing Approach block refused the review of S2 in the tree held for S2.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn plan_delta_in_a_held_tree_judges_its_own_standalone_tasks_alone() {
    let root = repo();
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let own = |id: &str, section: &str| {
        let text = format!("---\nid: {id}\ntitle: {id}'s bath\ntype: Lane\nkind: local/tooling\nrule: none: a bath alone\n---\n\n### {id} ({id}'s bath)\n\n{section}\n");
        std::fs::write(home.join(format!("{id}.md")), text).unwrap();
    };
    own("S2", "- **Approach**: the bath moves.\n\n### S2 Approach (checklist part A)\n\n1. **The goal.** a bath");
    let quote = "the GM said \"words nobody said\".";
    own("S3", quote);
    own("S4", "a well.\n\n### S4 part B (2099-01-01T00:00Z)\n\nx");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S2, S3, S4: filed"]);
    let held = |tasks: &[&str]| {
        let tree = karo_text::builder_pool::Tree {
            tree: root.to_path_buf(),
            feature: "standalone".to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: String::new(),
        };
        karo_text::builder_pool::write(&root.join(".git"), &[tree]).unwrap();
        run(&root, &["delta", "standalone"])
    };
    // a tree held for nothing of the home judges every section, as the coordinating session's does
    let whole = run(&root, &["delta", "standalone"]);
    assert!(
        whole.stderr.contains("stamped after the clock"),
        "{}",
        whole.stderr
    );
    let mine = held(&["S2"]);
    assert_eq!(mine.code, 0, "{}", mine.stderr);
    assert!(mine.stdout.contains("-blocks-S2-"), "{}", mine.stdout);
    let theirs = held(&["S3"]);
    assert_eq!(theirs.code, 1);
    let (quoted, missing) = (
        theirs.stderr.contains("S3.md:"),
        theirs.stderr.contains("no `### Txx Approach"),
    );
    assert!(
        quoted && missing && !theirs.stderr.contains("S4"),
        "{}",
        theirs.stderr
    );
    let ahead = held(&["S2", "S4"]);
    assert!(ahead.stderr.contains("S4 part B"), "{}", ahead.stderr);
    // a repair's id names no task, so its tree judges every section
    assert!(held(&["r12"]).stderr.contains("S4 part B"));
}

// Some 785 open tasks' stubs name the folder measurements once stood in: catches a builder sent there by its own stub, told of nothing.
#[test]
fn a_stub_that_names_the_old_measurements_folder_is_shown_with_the_new_place() {
    let all = super::super::template::stubs("T12");
    let told = |stub: &str| {
        let root = repo();
        feature_at(&root, Some(&format!("{PLAN}\n{stub}")), None, "451-x");
        run(&root, &["section", "451", "T12"])
            .stdout
            .contains("docs/records/measurements/, which is gone: a measurement is saved in docs/process/<IDENT>/measurements/")
    };
    assert_eq!((told(&all[3]), told(&all[1])), (true, false));
}
