// A measurement's section, or one of a task landing no code, carries a filled filing checklist and owes no plan review; an answer missing,
// or code in the tree, and it owes one.

use std::path::{Path, PathBuf};

use super::super::checklist::{
    answered, as_filed, builders, by_list, carries, lands_code, says_small_change, template,
};
use super::super::questions::tests as questions;
use super::super::status::owed_for;
use super::super::task::task_refusal;
use super::{feature_at, git, repo, run};

// T01's section, its checklist answered.
const SECTION: &str = "## T01 - a count\n\n- **Approach**: a count.\n\n### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both counts, in results.md's table.\n2. **The population and the share sampled.** All 596 landed tasks,\n   none sampled.\n3. **What it must run before.** T02, which reads its counts.\n4. **What is left and where filed.** The rest, filed as T02.\n";

// A repository holding feature 375-x with `section` as its plan, everything committed.
fn committed(section: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    let root = repo();
    let dir = feature_at(&root, Some(section), None, "375-x");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    (root, dir)
}

fn put(root: &Path, rel: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x\n").unwrap();
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_filled_checklist_stands_in_place_of_the_plan_review() {
    let (root, dir) = committed(SECTION);
    put(
        &root,
        "docs/process/NO_POLLING/measurements/2026-12-18/x/count.py",
    );
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let words = "T01's filing checklist stands in place of the plan review";
    assert!(said.stdout.contains(words), "{}", said.stdout);
    assert!(!said.stderr.contains("VOIDS"), "{}", said.stderr);
    // the stop and the tick hold nothing: no verdict was ever recorded
    karo_records::features::testkit::review(&dir, "{}");
    assert_eq!(task_refusal(&root, "375", "T01"), "");
    assert_eq!(owed_for(&dir, &["T01"]), None);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_checklist_with_an_answer_missing_is_refused_and_still_owes_the_review() {
    for (was, now, item) in [
        ("All 596 landed tasks,\n   none sampled.", "", "item 2"),
        ("T02, which reads its counts.", "<before what>", "item 3"),
        (
            "3. **What it must run before.** T02, which reads its counts.\n",
            "",
            "item 3",
        ),
        ("The rest, filed as T02.", "The rest, for later.", "item 4"),
        ("The rest, filed as T02.", "The rest, filed as T77.", "T77"),
    ] {
        let (root, dir) = committed(&SECTION.replace(was, now));
        let said = run(&root, &["decide", "375", "T01"]);
        assert_eq!(said.code, 2, "{item}: {}", said.stdout);
        assert!(said.stderr.contains(item), "{item}: {}", said.stderr);
        karo_records::features::testkit::review(&dir, "{}");
        // an id filed nowhere is `make decide`'s to read; the form alone is every judgment's
        let owed = owed_for(&dir, &["T01"]).is_some();
        assert_eq!(owed, item != "T77", "{item}");
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_checklist_beside_code_is_refused_for_the_review() {
    let (root, _dir) = committed(SECTION);
    put(&root, "rust/a.rs");
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let words = "T01's filing checklist is for work that lands no code, but rust/a.rs changed";
    assert!(said.stderr.contains(words), "{}", said.stderr);
}

// Catches a change of comments alone taken for code, and a page agents run on, a file of no text or a code line beside it let through.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_change_of_comments_alone_is_no_code() {
    let (root, _dir) = committed(SECTION);
    let write = |rel: &str, bytes: &[u8]| {
        put(&root, rel);
        std::fs::write(root.join(rel), bytes).unwrap();
    };
    write("rust/a.rs", b"// old\nfn a() {}\n");
    write("scripts/b.sh", b"# old\nb\n");
    write("rust/CLAUDE.md", b"old\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "code"]);
    write("rust/a.rs", b"// new\nfn a() {} // more\n");
    write("scripts/b.sh", b"# new\nb\n");
    let decided = || run(&root, &["decide", "375", "T01"]);
    let said = decided();
    assert_eq!(said.code, 0, "{}", said.stderr);
    let words = "T01's filing checklist stands in place of the plan review";
    assert!(said.stdout.contains(words), "{}", said.stdout);
    for (rel, bytes) in [
        ("rust/CLAUDE.md", b"new\n".as_slice()),
        ("rust/c.rs", b"// \xff\n"),
        ("rust/a.rs", b"// new\nfn b() {}\n"),
    ] {
        write(rel, bytes);
        let said = decided();
        assert_eq!(said.code, 2, "{rel}: {}", said.stdout);
        let words = format!("lands no code, but {rel} changed");
        assert!(said.stderr.contains(&words), "{rel}: {}", said.stderr);
        std::fs::remove_file(root.join(rel)).unwrap();
        git(&root, &["checkout", "-q", "HEAD", "--", "rust"]);
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn an_answer_ends_at_an_html_comment() {
    let marker = "<!-- plan-archive: T58 to T58 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->\n";
    let left = "The rest, filed as T02.";
    let nothing = SECTION.replace(left, "Nothing left.");
    let decided = |section: &str| {
        let (root, _dir) = committed(section);
        run(&root, &["decide", "375", "T01"])
    };
    // the marker a tick leaves on the section's tail names no task the checklist files, one marker or a run of them, a blank line before it
    // or none
    for tail in [format!("\n{marker}"), format!("{marker}{marker}")] {
        let said = decided(&format!("{nothing}{tail}"));
        assert_eq!(said.code, 0, "{tail}: {}", said.stderr);
    }
    // nor does its id answer for an item that names none
    let vague = SECTION.replace(left, "The rest, for later.");
    let said = decided(&format!("{vague}\n{marker}"));
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains("item 4"), "{}", said.stderr);
    // a comment between two items ends the first alone: the items after it are read still
    let between = nothing.replace("\n3. ", "\n<!-- a note -->\n3. ");
    assert!(answered(&between));
    assert!(!answered(&between.replace("Nothing left.", "")));
}

// A page read for the work appends to the attempts log, which is no work of the builder's - the checklist stands beside it, and it alone
// asks for none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn the_attempts_log_a_fetch_writes_is_no_code() {
    karo_project::testkit::shop();
    let (root, _dir) = committed(SECTION);
    put(&root, karo_project::here().file("attempts-log").unwrap());
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let words = "T01's filing checklist stands in place of the plan review";
    assert!(said.stdout.contains(words), "{}", said.stdout);
    // that path alone: another record a tool reads is code still
    assert!(lands_code("research/not-kept.jsonl"));
    assert!(lands_code(".settings/knobs.json") && lands_code(".settings/CLAUDE.md"));
    let log = karo_project::here().file("attempts-log").unwrap();
    assert!(lands_code(&format!("rust/{log}")));
    // the builders' rules are run on wherever they stand; the documents beside them are none
    assert!(lands_code("docs/instructions/builder/common.md"));
    assert!(!lands_code("docs/process/rust-code.md"));
    // a glossary entry is none, in its number folder too
    for term in ["w.json", "20000/20700-w.json"] {
        let terms = karo_gate_comments::comment_form::only::terms();
        assert!(!lands_code(&format!("{terms}{term}")));
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn the_attempts_log_alone_is_no_work_done() {
    karo_project::testkit::shop();
    let (root, _dir) = committed("## T01 - a count\n\n- **Approach**: a count.\n");
    let held = karo_text::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: "375".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&root.join(".git"), &[held]).unwrap();
    put(&root, karo_project::here().file("attempts-log").unwrap());
    let alone = run(&root, &["decide", "375", "T01"]);
    assert!(
        alone.stdout.contains("MODE 4: PLAN REVIEW"),
        "{}",
        alone.stderr
    );
    put(
        &root,
        "docs/process/NO_POLLING/measurements/2026-12-18/x/results.md",
    );
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains("lands no code"), "{}", said.stderr);
}

// A builder's tree whose work is no code is given the checklist, not a review's bundle; with code, or outside a builder's tree, the bundle.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_builder_s_tree_with_no_code_is_given_the_checklist() {
    let (root, _dir) = committed("## T01 - a count\n\n- **Approach**: a count.\n");
    put(
        &root,
        "docs/process/NO_POLLING/measurements/2026-12-18/x/results.md",
    );
    let outside = run(&root, &["decide", "375", "T01"]);
    assert!(
        outside.stdout.contains("MODE 4: PLAN REVIEW"),
        "{}",
        outside.stderr
    );
    let held = karo_text::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: "375".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&root.join(".git"), &[held]).unwrap();
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let heading = "### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** <";
    assert!(said.stderr.contains(heading), "{}", said.stderr);
    put(&root, "rust/a.rs");
    let code = run(&root, &["decide", "375", "T01"]);
    assert!(
        code.stdout.contains("MODE 4: PLAN REVIEW"),
        "{}",
        code.stderr
    );
}

// T01's checklist as `make task-add` files it: the last answer still to come.
const FILED: &str = "### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** both\n2. **The population and the share sampled.** all of it\n3. **What it must run before.** nothing waits\n4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>\n";

// A checklist as filed is part of the task's unfilled stub - withdrawn with it, owed by no other task's review - until its builder answers
// the last item; and `make plan-section` prints what the filer answered, in the stub's lines.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_checklist_as_filed_is_a_stub_whose_answers_are_still_printed() {
    use super::super::template::{stub_block, stubs, without_stub};
    let stub = &stubs("T01")[1];
    let plan = format!("{stub}\n{FILED}\n### T02 (b)\n\ny\n");
    assert!(stub_block("T01", FILED) && stub_block("T01", &format!("{FILED}\n")));
    assert!(!stub_block("T02", FILED));
    let left = without_stub(&plan, "T01");
    assert_eq!(left, Ok(Some("### T02 (b)\n\ny\n".to_owned())));
    let alone = without_stub(&format!("{stub}\n{FILED}"), "T01");
    assert_eq!(alone, Ok(Some(String::new())));
    let (root, _dir) = committed(&plan);
    let said = run(&root, &["section", "375", "T01"]).stdout;
    assert!(said.contains("holds only its unfilled stub"), "{said}");
    for line in FILED.lines() {
        assert!(said.contains(&format!("\t{line}\n")), "{line}: {said}");
    }
    // the last item answered: the builder's own section
    let prompt = "<`Nothing left.`, or each part left and its open task, `filed as T<m>`>";
    let done = FILED.replace(prompt, "Nothing left.");
    assert!(!stub_block("T01", &done));
    let filled = without_stub(&plan.replace(FILED, &done), "T01");
    assert_eq!(filled, Err(()));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn the_filer_s_three_answers_make_the_checklist_as_filed() {
    // one word is no answer
    let given = ["both", "all of it", "nothing waits"].map(str::to_owned);
    let short = as_filed(&given).unwrap_err();
    assert!(short.starts_with("FIGURES=\"<each figure"), "{short}");
    assert!(!short.contains("BEFORE="), "{short}");
    let full = ["both of its counts", "all of it", "nothing waits"].map(str::to_owned);
    let block = as_filed(&full).unwrap();
    let want = FILED
        .replace("### T01", "### {T}")
        .replace(" both\n", " both of its counts\n");
    assert_eq!(block, format!("\n{want}"));
    assert!(carries(&block));
    assert!(!carries("### {T} - a count\n\n- **Approach**: a count.\n"));
    // nor is a prompt left as it was printed
    let prompt = [
        "both of its counts",
        "<how many there are>",
        "nothing waits",
    ];
    let unsaid = as_filed(&prompt.map(str::to_owned)).unwrap_err();
    assert!(unsaid.starts_with("POPULATION=\"<how many"), "{unsaid}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_checklist_ends_at_the_next_heading() {
    assert!(answered(&format!("{SECTION}\n### T01 Notes\n\nmore\n")));
    // what is left is said under a later heading, not in the last item
    let left = "The rest, filed as T02.";
    let late = SECTION.replace(left, "The rest, for later.");
    assert!(!answered(&format!("{late}\n### T01 Notes\n\n{left}\n")));
}

// Outside a repository there is no builders' pool to be a tree of.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_directory_outside_a_repository_is_no_builder_s_tree() {
    assert!(!builders(Path::new("/proc")));
}

// Would catch a section that says small change still sent to review or held at the stop, or the words inside a sentence, with nothing
// after them or with the template's prompt taken for the line.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_section_that_says_small_change_owes_no_plan_review() {
    let section = "## T01 - a bound\n\n- **Approach**: one bound.\n\n**Small change.** The bound is one too low.\n";
    let (root, dir) = committed(section);
    put(&root, "rust/a.rs");
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let words = "T01's section says small change - no plan review is owed";
    assert!(said.stdout.contains(words), "{}", said.stdout);
    karo_records::features::testkit::review(&dir, "{}");
    assert_eq!(task_refusal(&root, "375", "T01"), "");
    assert_eq!(owed_for(&dir, &["T01"]), None);
    for none in [
        "a line `**Small change.** One` in a sentence",
        "**Small change.**\n",
        "**Small change.** <what changes and why>\n",
    ] {
        assert!(!says_small_change(none), "{none}");
    }
}

// T01's section as filed with the Measurement list, `said` in every place for an answer.
fn listed_section(said: &str) -> String {
    let list = questions::block("Measurement", &["quick count"]).replace("T07", "T01");
    let list = list.replace("<one or two sentences naming what you saw>", said);
    let block = by_list().replace("{T}", "T01");
    format!("## T01 - a count\n\n- **Approach**: a count.\n{block}{list}")
}

// Would catch a measurement asked for the checklist's items beside its list, or let off the review with the list unanswered.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_measurement_list_answered_stands_for_the_checklist_s_items() {
    let done = listed_section("the counts of S1090");
    assert!(answered(&done));
    let blank = listed_section("<one or two sentences naming what you saw>");
    assert!(!answered(&blank));
    // a list copied for a task built inside this one is no list of its own
    let inside = done.replace("measurements.md)", "measurements.md), for T02");
    assert!(inside != done && !answered(&inside));
    // the line alone, its list gone, answers nothing
    let block = by_list().replace("{T}", "T01");
    assert!(!answered(&format!("## T01 - a count\n{block}")));
    let (root, dir) = committed(&done);
    let said = run(&root, &["decide", "375", "T01"]);
    let words = "T01's filing checklist stands in place of the plan review";
    assert!(
        said.stdout.contains(words),
        "{}{}",
        said.stdout,
        said.stderr
    );
    karo_records::features::testkit::review(&dir, "{}");
    assert_eq!(owed_for(&dir, &["T01"]), None);
    // code in the work brings the review back
    put(&root, "rust/a.rs");
    let said = run(&root, &["decide", "375", "T01"]);
    assert!(
        said.stderr.contains("but rust/a.rs changed"),
        "{}",
        said.stderr
    );
    // the list alone is asked about, never the four items
    let (root, _dir) = committed(&blank);
    let said = run(&root, &["decide", "375", "T01"]);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains("T01's questions"), "{}", said.stderr);
    assert!(
        !said.stderr.contains("filing checklist leaves"),
        "{}",
        said.stderr
    );
    // a filing before the change carries both, and its four items are asked no more
    let both = done.replace(block.trim_start(), FILED);
    assert!(both.contains("**What is left") && answered(&both));
}

// Would catch a builder whose measurement lands no code told to write out the four items its list holds, and the line taken for a section
// somebody wrote.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn the_checklist_a_measurement_is_told_to_add_is_the_line_alone() {
    let block = by_list().replace("{T}", "T01");
    let block = block.trim_start();
    let section = listed_section("the counts of S1090").replace(block, "");
    let told = template("T01", &section);
    assert_eq!(told.trim_end(), block.trim_end());
    assert!(template("T01", "## T01 - x\n").contains("Every figure the line names"));
    use super::super::template::{stub_block, stubs, without_stub};
    assert!(stub_block("T01", block) && !stub_block("T02", block));
    let alone = without_stub(&format!("{}\n{block}", stubs("T01")[1]), "T01");
    assert_eq!(alone, Ok(Some(String::new())));
}
