// A task built inside another's section: the line read, and the host found in plan.md or plan-done.md with its verdict.

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use karo_text::builder_pool;
use serde_json::json;

use super::{box_suffix, builds, built_inside, built_inside_box, named, Host};
use crate::checks::scratch;
use crate::plan::sections::{block_digest, blocks, digest, task_sections};
use crate::plan::template::{stubs, without_stub};

const HOST: &str = "### T10 (the host)\n\n- **Approach**: one change.\n\nBuilt here: T11 - the half it absorbed\n- Built here: T12 - a list item\nBuilt here: T13 -\n\n";

fn review_of(plan: &str, task: &str) -> serde_json::Value {
    let sec = task_sections(plan).remove(task).unwrap();
    json!({"tasks": {task: {"verdict": "CLEAR", "section_sha256": digest(sec.as_bytes())}}})
}

#[test]
fn a_built_here_line_is_its_own_line_naming_a_task_and_what() {
    let found = named(HOST);
    let ids: Vec<&str> = found.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(ids, ["T11", "T12"]);
    assert_eq!(found[0].2, "the half it absorbed");
    assert_eq!(&HOST[found[0].0..found[0].0 + 11], "Built here:");
    assert!(named("it says Built here: T11 - mid-line\n").is_empty());
}

#[test]
fn the_host_is_found_with_its_verdict_wherever_its_section_stands() {
    let dir = scratch("built-inside");
    let d = dir.path();
    let stub = stubs("T11")[1].clone();
    // the stub before the host, after it, and last in the file: the host's section and its verdict are the same in each
    for plan in [
        format!("{stub}\n{HOST}### T20 (other)\n\ntext\n"),
        format!("{HOST}{stub}\n### T20 (other)\n\ntext\n"),
        format!("### T20 (other)\n\ntext\n\n{HOST}{stub}"),
    ] {
        plan_files(&d, &plan);
        assert_eq!(built_inside(d, "T11").map(|h| h.clear), Some(false));
        karo_records::features::testkit::review(&d, review_of(&plan, "T10").to_string());
        let want = Host {
            task: "T10".to_owned(),
            what: "the half it absorbed".to_owned(),
            clear: true,
            archived: false,
            section: task_sections(&plan)["T10"].clone(),
        };
        assert_eq!(built_inside(d, "T11"), Some(want.clone()));
        // ...and still current once the stub is gone
        let left = without_stub(&plan, "T11").unwrap().unwrap();
        plan_files(&d, &left);
        assert_eq!(built_inside(d, "T11"), Some(want));
        std::fs::remove_file(karo_records::features::review_record::path(&d)).unwrap();
    }
    // a task no section names, and a section naming its own task
    assert_eq!(built_inside(d, "T14"), None);
    plan_files(&d, "### T14 (self)\n\nBuilt here: T14 - itself\n");
    assert_eq!(built_inside(d, "T14"), None);
    // the host archived to plan-done.md at its tick, before this task's
    let done = format!("## archived\n\n{HOST}");
    plan_files(&d, &stub);
    std::fs::write(d.join("plan-done.md"), &done).unwrap();
    karo_records::features::testkit::review(&d, review_of(&done, "T10").to_string());
    let host = built_inside(d, "T12").unwrap();
    assert!(host.clear && host.archived && host.task == "T10");
    assert_eq!(host.section, task_sections(&done)["T10"]);
    // the archived host's verdict moved to a review part by the split, the flat record live only, still read
    let mut part = review_of(&done, "T10");
    part["part"] = serde_json::json!("a part");
    let at = d.join("archive");
    std::fs::create_dir_all(at.join("plan-review")).unwrap();
    std::fs::write(at.join("plan-review/001-T10-T10.json"), part.to_string()).unwrap();
    let parts = json!(["plan-review/001-T10-T10.json"]);
    let index = json!({"parts": {"plan-review.json": parts}, "tasks": {"plan-review.json": {"T10": parts}}});
    std::fs::write(at.join("index.json"), index.to_string()).unwrap();
    karo_records::features::testkit::review(&d, "{\"blocks\": {}, \"tasks\": {}}");
    assert!(built_inside(d, "T12").unwrap().clear);
}

// The host archived last, recorded by its blocks alone, in a feature whose closed task files' sections are read after it: the blank line
// that parts them is none of its text (527 T24's tick, refused 2026-12-25). A word changed in it is still no reviewed text.
#[test]
fn an_archived_host_is_current_where_a_closed_task_file_s_section_follows_it() {
    let dir = scratch("built-inside-last");
    let d = dir.path().join("1-x");
    std::fs::create_dir_all(d.join("tasks/closed")).unwrap();
    let host = HOST.strip_suffix('\n').unwrap();
    let blocks: serde_json::Map<String, serde_json::Value> = blocks(host)
        .into_iter()
        .map(|(k, b, _)| (k, json!({"verdict": "CLEAR", "sha256": block_digest(&b)})))
        .collect();
    let review = json!({"blocks": blocks, "tasks": {}}).to_string();
    karo_records::features::testkit::review(&d, review);
    std::fs::write(d.join("plan-done.md"), format!("## archived\n\n{host}")).unwrap();
    let clear = || built_inside(&d, "T11").unwrap().clear;
    assert!(clear());
    let closed =
        "---\nid: F1.T03\ntitle: a closed one\ntype: Lane\n---\n\n### T03 (closed)\n\ntext\n";
    std::fs::write(d.join("tasks/closed/F1.T03.md"), closed).unwrap();
    let read = crate::plan::once::plan_done(&d);
    assert!(read.contains("### T03 (closed)"), "{read}");
    assert!(clear());
    let other = host.replace("one change", "another change");
    std::fs::write(d.join("plan-done.md"), format!("## archived\n\n{other}")).unwrap();
    assert!(!clear());
}

// A host's own `Built here:` tasks, read for its hand-in's tick: none before its review is CLEAR, nor once it is archived.
#[test]
fn a_host_builds_what_its_clear_open_section_names() {
    let dir = scratch("builds");
    let d = dir.path();
    let plan = format!("{HOST}Built here: T10 - itself\n");
    plan_files(&d, &plan);
    assert!(builds(d, "T10").is_empty());
    let review = review_of(&plan, "T10").to_string();
    karo_records::features::testkit::review(&d, review);
    assert_eq!(builds(d, "T10"), ["T11", "T12"]);
    // the archive, a pile of every closed task, is not read for it
    let _ = karo_os::held::makes();
    assert!(builds(d, "T11").is_empty());
    let made = karo_os::held::makes();
    assert!(made.contains_key("plan.md"), "{made:?}");
    assert!(!made.contains_key("plan-done.md"), "{made:?}");
    std::fs::rename(d.join("plan.md"), d.join("plan-done.md")).unwrap();
    assert!(builds(d, "T10").is_empty());
}

// Catches a host whose section owes no plan review - a filing checklist, a small change, wording alone - read as not CLEAR: no verdict is
// ever given on it, so the task it built could never be ticked (494 T12 with T13).
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn a_host_whose_section_owes_no_review_builds_as_a_clear_one_does() {
    let dir = scratch("builds-unreviewed");
    let d = dir.path();
    let checklist = "### T10 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n\n";
    for owes_none in [
        checklist,
        "**Small change.** one line, for a reason\n\n",
        "#### T10 Decisions\n\n**Wording only.** the words\n\n",
    ] {
        let plan = format!("{HOST}{owes_none}");
        plan_files(&d, &plan);
        assert!(built_inside(d, "T11").unwrap().clear, "{owes_none}");
        assert_eq!(builds(d, "T10"), ["T11", "T12"], "{owes_none}");
    }
    // a checklist with an item unanswered still owes its review
    let half = format!("{HOST}{}", checklist.replace("Nothing left.", ""));
    plan_files(&d, half);
    assert!(!built_inside(d, "T11").unwrap().clear);
    assert!(builds(d, "T10").is_empty());
}

#[test]
fn a_built_inside_box_is_ticked_and_ends_with_the_tick_s_words() {
    let line = format!("- [x] T11 the half{}", box_suffix("T10"));
    assert_eq!(built_inside_box(&line), Some("T10"));
    assert_eq!(built_inside_box(&format!("{line}\n")), Some("T10"));
    assert_eq!(
        built_inside_box("- [X] T11 b built inside T9a"),
        Some("T9a")
    );
    // open, the words mid-line (a title saying them), or no id after them: none
    assert_eq!(
        built_inside_box("- [ ] T11 the half built inside T10"),
        None
    );
    assert_eq!(
        built_inside_box("- [x] T11 a task built inside T10 is refused"),
        None
    );
    assert_eq!(built_inside_box("- [x] T11 built inside another"), None);
}

// `make decide` holds each `Built here:` line to an open box with an unfilled stub, or one already ticked built inside the section's
// own task (a section decided again).
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn make_decide_holds_a_built_here_line_to_an_open_task_with_an_unfilled_stub() {
    let dir = scratch("built-here-decide");
    let d = &dir.path().join("specs/open/features/1-x");
    std::fs::create_dir_all(d).unwrap();
    let section = "### T10 (host)\n\nBuilt here: T11 - one\nBuilt here: T12 - two\nBuilt here: T13 - three\nBuilt here: T14 - four\nBuilt here: T10 - self\nBuilt here: T15 - five\n";
    let tasks = "- [ ] T10 host\n- [ ] T11 open, stub\n- [ ] T12 open, filled\n- [x] T13 ticked by a landing\n";
    task_files(&d, tasks);
    std::fs::write(
        d.join("tasks-done.md"),
        format!("- [x] T15 five{}\n", box_suffix("T10")),
    )
    .unwrap();
    let plan = format!(
        "{section}\n{}\n### T12 (filled)\n\nthe wells drawn\n",
        stubs("T11")[2]
    );
    plan_files(&d, plan);
    let members = ["T10".to_owned()];
    let found = super::decide_findings(d, section, &members);
    let said: Vec<&str> = found.iter().map(|(_, w)| w.as_str()).collect();
    assert_eq!(said.len(), 4, "{said:?}");
    assert!(
        said[0].starts_with("T12's plan section has been filled in")
            && said[0].ends_with("'Built here: T12 - two'")
    );
    assert!(said[1].starts_with("T13 is ticked, and not built inside"));
    assert!(said[2].starts_with("T14 is no filed task"));
    assert!(said[3].starts_with("T10 is a task this section itself decides"));
    assert_eq!(
        &section[found[0].0 .0..found[0].0 .1],
        "Built here: T12 - two"
    );
    // through the lint's report, its rule said once with each finding placed
    let report = crate::plan::lint::decide_refusal(
        d,
        section,
        section,
        &crate::plan::lint::decide_findings(d, section, &members),
        None,
    );
    assert!(
        report.contains("cannot close as built inside this section")
            && report.contains("T14 is no filed task")
    );
    // T15 built inside another task: ticked, and not this one's
    assert_eq!(
        super::decide_findings(d, section, &["T20".to_owned()])
            .iter()
            .filter(|(_, w)| w.starts_with("T15"))
            .count(),
        1
    );
}

// A task filed with its finding in its own file and no template stands as one built here while it says what its filing wrote. Would catch
// `make decide` refusing the host's line for the text the watchdog wrote (S2542 in S2538, S2576), and one worked on since passed.
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn a_built_here_line_may_name_a_task_that_says_what_its_filing_wrote() {
    let root = crate::plan::tests::repo();
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let put = |id: &str, text: &str| {
        let text = format!("---\nid: {id}\ntitle: one\ntype: Lane\n---\n\n{text}\n");
        std::fs::write(home.join(format!("{id}.md")), text).unwrap();
    };
    let section = "### S1 (the host)\n\nBuilt here: S2 - its half\n";
    let found = "### S2 (found by the watchdog and filed by promotion's runner)\n\nlook 1 at S9.";
    put("S1", section);
    put("S2", found);
    let said = || super::decide_findings(&home, section, &["S1".to_owned()]);
    // no commit holds it: nothing says it was filed so
    assert_eq!(said().len(), 1);
    crate::plan::tests::git(&root, &["add", "-A"]);
    crate::plan::tests::git(&root, &["commit", "-qm", "filed"]);
    assert_eq!(said(), []);
    put("S2", &format!("      folded in: seen again\n\n{found}"));
    assert_eq!(said(), []);
    put("S2", &format!("{found}\n\n- **Approach**: its own."));
    assert!(said()[0]
        .1
        .starts_with("S2's plan section has been filled in"));
}

// A task another builder's tree holds is refused, naming the tree; one held with the section's own task, or by nobody, stands. It would
// catch a hand-in ticking a task under the builder at work on it (527 T77).
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn a_built_here_line_naming_a_task_another_builder_holds_is_refused() {
    let root = scratch("built-inside-held");
    let r = root.path();
    let d = r.join("specs/open/features/477-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::create_dir_all(r.join(".git")).unwrap();
    task_files(&d, "- [ ] T10 host\n- [ ] T11 one\n");
    plan_files(&d, &stubs("T11")[1]);
    let said = |trees: &[(&str, &str, &[&str])]| {
        let trees: Vec<builder_pool::Tree> = trees
            .iter()
            .map(|(tree, feature, tasks)| builder_pool::Tree {
                tree: tree.into(),
                feature: (*feature).to_owned(),
                tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
                since: "2026-12-25T00:00:00Z".to_owned(),
            })
            .collect();
        builder_pool::write(&r.join(".git"), &trees).unwrap();
        let section = "### T10 (host)\n\nBuilt here: T11 - one\n";
        super::decide_findings(&d, section, &["T10".to_owned()])
    };
    assert!(said(&[]).is_empty());
    let found = said(&[("/p/b1", "477", &["T10"]), ("/p/b2", "477", &["T11"])]);
    assert_eq!(found.len(), 1);
    let why = "T11 is held by another builder's tree (/p/b2)";
    assert!(found[0].1.starts_with(why));
    assert!(said(&[("/p/b1", "477", &["T10", "T11"])]).is_empty());
    assert!(said(&[("/p/b2", "478", &["T11"])]).is_empty());
}

// The section template's bold field form, `- **Built here**: T<n> - <what>`, names the task as the bare line does - its host found,
// `make decide`'s finding spanning the line as written.
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn the_bold_field_form_names_a_task_built_here_as_the_bare_line_does() {
    let host = "### T15 (the host)\n\n- **Approach**: one change.\n- **Built here**: T17 - refs.json's derived lists out of `stale`'s comparison.\n**Built here**: T18 - unlisted\n";
    let found = named(host);
    let ids: Vec<&str> = found.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(ids, ["T17", "T18"]);
    assert_eq!(
        found[0].2,
        "refs.json's derived lists out of `stale`'s comparison."
    );
    // mid-line, or a half-bold field, is still none
    assert!(named("it says **Built here**: T11 - mid-line\n").is_empty());
    assert!(named("- **Built here: T11 - one star pair\n").is_empty());
    let dir = scratch("built-inside-bold");
    let d = &dir.path().join("specs/open/features/1-x");
    std::fs::create_dir_all(d).unwrap();
    let done = format!("## archived\n\n{host}");
    plan_files(&d, &stubs("T17")[1]);
    std::fs::write(d.join("plan-done.md"), &done).unwrap();
    karo_records::features::testkit::review(&d, review_of(&done, "T15").to_string());
    let got = built_inside(d, "T17").unwrap();
    assert!(got.clear && got.archived && got.task == "T15");
    // make decide: the finding spans the line as written, bold and all
    task_files(&d, "- [ ] T15 host\n");
    let found = super::decide_findings(d, host, &["T15".to_owned()]);
    assert_eq!(found.len(), 2);
    assert!(found[0].1.starts_with("T17 is no filed task"));
    assert_eq!(
        &host[found[0].0 .0..found[0].0 .1],
        "- **Built here**: T17 - refs.json's derived lists out of `stale`'s comparison."
    );
}

// A task `make builder-done ALSO=` named built by another task's hand-in - the pool log's `done` line holding it in its `also` list -
// is built inside that task, though the carrier's section names it only mid-line, which no `Built here:` line reads; with no host found,
// its tick would be refused for its unfilled stub. Another feature's `also` entry, a feature's other task and a done line of another
// feature are none.
#[test]
fn a_task_a_hand_in_built_with_also_is_built_inside_its_carrier() {
    let root = scratch("built-inside-also");
    let r = root.path();
    let d = r.join("specs/open/features").join("477-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::create_dir_all(r.join(".git")).unwrap();
    let host = "### T436 (the host)\n\n- **Approach**: one change. Built here: T441 - mid-line, unread.\n\n";
    let plan = format!("{host}{}", stubs("T441")[1]);
    plan_files(&d, &plan);
    assert_eq!(built_inside(&d, "T441"), None);
    let log = [
        r#"{"event":"done","detail":"477 T436","commit":"a","also":["T441","T442","481:T09"]}"#,
        r#"{"event":"done","detail":"481 T08","commit":"b","also":["T443"]}"#,
        r#"{"event":"brief","detail":"477 T444","also":["T445"]}"#,
    ];
    std::fs::write(
        r.join(".git").join("builder-pool.log"),
        log.join("\n") + "\n",
    )
    .unwrap();
    let got = built_inside(&d, "T441").unwrap();
    assert_eq!(
        (got.task.as_str(), got.clear, got.archived),
        ("T436", false, false)
    );
    assert_eq!(got.what, super::ALSO);
    karo_records::features::testkit::review(&d, review_of(&plan, "T436").to_string());
    assert!(built_inside(&d, "T441").unwrap().clear);
    // the carrier archived at its tick: read in plan-done.md
    plan_files(&d, &stubs("T442")[1]);
    std::fs::write(d.join("plan-done.md"), format!("## archived\n\n{host}")).unwrap();
    let got = built_inside(&d, "T442").unwrap();
    assert!(got.archived && got.task == "T436");
    for none in ["T09", "T443", "T445", "T436"] {
        assert_eq!(built_inside(&d, none), None, "{none}");
    }
}

// A `Built here:` naming a task mid-line is read by no tick, so `make decide` flags it and names the own-line form; the own-line forms
// and a mention in a code span are not flagged.
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn a_built_here_mid_line_is_flagged_with_the_own_line_form() {
    let dir = scratch("built-here-mid-line");
    let d = &dir.path().join("specs/open/features/1-x");
    std::fs::create_dir_all(d).unwrap();
    task_files(&d, "- [ ] T10 host\n- [ ] T11 open\n");
    let section = "### T10 (host)\n\nthe count is asked of a name. Built here: T11 - the left count, filed by T10\n  Built here: T12 - indented\nwritten `Built here: T13 - quoted` in a span\nBuilt here: T11 - own line\n- **Built here**: T11 - bold field\n";
    plan_files(&d, format!("{section}\n{}\n", stubs("T11")[2]));
    let whole = whole_plan(d);
    let members = ["T10".to_owned()];
    let found = crate::plan::lint::decide_findings(d, section, &members);
    let report = crate::plan::lint::decide_refusal(d, &whole, section, &found, None);
    assert!(report.starts_with("2 findings"), "{report}");
    assert!(report.contains("not at a line's start, so no tick reads it"));
    let placed: Vec<&str> = report
        .lines()
        .filter(|l| l.starts_with("  tasks/F1.T10.md:"))
        .collect();
    let want = [
        "  tasks/F1.T10.md:9: T11 named mid-line: 'Built here: T11 - the left count, filed by T10'",
        "  tasks/F1.T10.md:10: T12 named mid-line: 'Built here: T12 - indented'",
    ];
    assert_eq!(placed, want, "{report}");
}

// The tasks a host's hand-ins carried under ALSO=, read back from the pool's `done` lines - every such line of the host, in order, once
// each, its other feature's entries and another host's lines none; a log with no such line, or no git directory, none.
#[test]
fn a_host_s_also_tasks_are_read_back_from_its_done_lines() {
    let root = scratch("carried-also");
    let r = root.path();
    let d = r.join("specs/open/features").join("495-x");
    std::fs::create_dir_all(&d).unwrap();
    assert!(super::carried(&d, "T68").is_empty());
    std::fs::create_dir_all(r.join(".git")).unwrap();
    assert!(super::carried(&d, "T68").is_empty());
    let log = [
        r#"{"event":"done","detail":"495 T68","commit":"a","also":["T05","481:T09"]}"#,
        r#"{"event":"done","detail":"495 T69","commit":"b","also":["T06"]}"#,
        r#"{"event":"done","detail":"495 T68","commit":"c","also":["T05","T07"]}"#,
        r#"{"event":"done","detail":"481 T68","commit":"d","also":["T08"]}"#,
        r#"{"event":"brief","detail":"495 T68","also":["T09"]}"#,
    ];
    std::fs::write(
        r.join(".git").join("builder-pool.log"),
        log.join("\n") + "\n",
    )
    .unwrap();
    assert_eq!(super::carried(&d, "T68"), ["T05", "T07"]);
    assert_eq!(super::carried(&d, "T69"), ["T06"]);
    assert!(super::carried(&d, "T05").is_empty());
    // a directory with no name of its own (the filesystem's root) names no feature: none
    assert!(super::carried(std::path::Path::new("/"), "T68").is_empty());
}

// Whether a standalone task's own section names one built inside it, asked without the home's other files: a reader that listed them all
// would make a hand-in of one task pay for thousands. A line in another task's section is not the host's.
#[test]
fn a_standalone_host_is_asked_of_its_own_file_alone() {
    let dir = scratch("standalone-builds");
    let home = dir.path().join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let put = |id: &str, text: &str| {
        let text = format!("---\nid: {id}\ntitle: one\ntype: Lane\n---\n\n{text}\n");
        std::fs::write(home.join(format!("{id}.md")), text).unwrap();
    };
    put("S1", "### S1 (the host)\n\nBuilt here: S2 - its half");
    put("S2", "none");
    put("S3", "### S3 (another)\n\nalone");
    let asks = |hosts: &[&str]| super::standalone_builds(&home, hosts);
    assert!(asks(&["S1"]) && asks(&["S3", "S1"]));
    assert!(!asks(&["S3"]) && !asks(&["S2"]) && !asks(&["S9"]) && !asks(&[]));
    // the short list is let go with the hold: the next reader has every file
    assert_eq!(karo_records::features::task_view::of_dir(&home).len(), 3);
}

// The archive is cut into sections only where a line of it names the task: read, and no host found, where none does.
#[test]
fn a_task_no_line_names_has_no_host_in_either_text() {
    let dir = scratch("built-inside-none");
    let d = dir.path();
    plan_files(&d, HOST);
    std::fs::write(d.join("plan-done.md"), HOST.replace("T1", "T3")).unwrap();
    assert_eq!(built_inside(d, "T99"), None);
    // named mid-line alone, in no form a tick reads
    assert_eq!(built_inside(d, "T13"), None);
    assert_eq!(built_inside(d, "T31").map(|h| h.archived), Some(true));
}
