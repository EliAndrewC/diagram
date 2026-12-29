// How a feature's review rounds are counted against their caps: the spec's, and a task's plan rounds by its section, its bundle and its
// repair.

use super::*;

#[test]
fn past_the_spec_cap_the_arbiter_rules() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
    let d = world("cap");
    let c = plain(&d);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    std::fs::write(round_file(&d, "301-x"), "5\n").unwrap();
    let o = spec("MODE 2 of specs/open/features/301-x", &d, &c);
    assert_eq!(o.rule, "spec-round-cap");
    assert!(
        refused(&o, "BLOCKED: round 6 of feature 301-x's spec review")
            && refused(
                &o,
                "make arbiter-bundle TRIGGER=\"round:spec-fidelity|301-x#1@6"
            )
    );
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "5\n"
    );
    let o = spec(
        "MODE 2 of specs/open/features/301-x ARBITER_OK=\"the fixture cannot build it\"",
        &d,
        &c,
    );
    assert_eq!(o.rule, "mode-3-preamble-stale-ok");
    ruled(
        &d,
        &[
            "round:spec-fidelity|301-x#1@7:continue",
            "round:spec-fidelity|301-x#1@8:continue",
        ],
    );
    std::fs::write(round_file(&d, "301-x"), "6\n").unwrap();
    assert_eq!(
        spec("MODE 2 of specs/open/features/301-x", &d, &c).event,
        "rewrote"
    );
    ruled(
        &d,
        &[
            "round:spec-fidelity|301-x#1@7:continue",
            "round:spec-fidelity|301-x#1@8:accept",
        ],
    );
    assert!(
        rewritten(&spec("MODE 2 of specs/open/features/301-x", &d, &c))["prompt"]
            .as_str()
            .unwrap()
            .contains("round 1 of feature")
    );
}

// A task's own section rounds count through its CLEAR; a CLEAR of a review that names another task's section too ends the count
// of the reviews that name both, and the task's own rounds before it still count.
#[test]
fn a_tasks_plan_rounds_count_through_its_own_clear() {
    let d = world("plan");
    let dir = d.join("specs/open/features/301-x");
    let r = |v: &str, b: &[&str]| json!({"verdict": v, "blocks": b});
    let rows = |clear: &[&str]| json!({"block_reviews": [r("BLOCKED", &["### T14 D"]), r("CLEAR", clear), r("BLOCKED", &["### T14 A"]), r("BLOCKED", &["### T03 D"]), r("BLOCKED", &["## T14 D"]), r("CLEAR", &["### T140 D"])]});
    karo_records::features::testkit::review(&dir, rows(&["### T14 D"]).to_string());
    assert_eq!(plan_rounds(&dir, "T14"), 4);
    karo_records::features::testkit::review(&dir, rows(&["### T14 D", "### T03 D"]).to_string());
    assert_eq!(plan_rounds(&dir, "T14"), 3);
    assert_eq!(plan_rounds(&d.join("none"), "T14"), 0);
}

// A stub rides in other tasks' bundles and is BLOCKED there on their points. Those are no rounds of its section, written or not,
// and its first round once written counts from one. A real section's BLOCKED rounds beside it still count.
#[test]
fn a_blank_stub_s_rounds_count_nothing_and_its_written_section_counts_from_zero() {
    let d = world("plan-stub");
    let dir = d.join("specs/open/features/301-x");
    let stub = format!("### T48 {}", karo_os::plan_text::STUB_TITLE);
    let both = |v: &str| json!({"verdict": v, "blocks": ["### T05 D", stub, "### T48 Approach (checklist part A)"]});
    let stub_era = [both("BLOCKED"), both("BLOCKED"), both("BLOCKED")];
    let reviews = json!({"block_reviews": stub_era});
    karo_records::features::testkit::review(&dir, reviews.to_string());
    assert_eq!((plan_rounds(&dir, "T48"), plan_rounds(&dir, "T05")), (0, 3));
    // the section written (its heading no longer the template's) and reviewed once since
    let written = json!({"verdict": "BLOCKED", "blocks": ["### T48 (the handout)", "### T48 Approach (checklist part A)"]});
    let reviews =
        json!({"block_reviews": [both("BLOCKED"), both("BLOCKED"), both("BLOCKED"), written]});
    karo_records::features::testkit::review(&dir, reviews.to_string());
    assert_eq!(plan_rounds(&dir, "T48"), 1);
}

// The count reads only the block reviews' `blocks`, `verdict` and `declared`, since the file is megabytes long. What it skips is
// never made a value: a number past f64 there, which a whole parse refuses, counting 0, leaves the count as it is.
#[test]
fn a_plan_round_count_reads_the_block_reviews_alone() {
    let d = world("plan-slim");
    let dir = d.join("specs/open/features/301-x");
    let text = r####"{"feature": "301-x", "block_reviews": [{"verdict": "BLOCKED", "blocks": ["### T14 D"], "decisions": [{"n": 1e400}]}, {"reviewed": 1e400, "verdict": "BLOCKED", "blocks": ["### T14 A"]}], "tasks": {"T14": 1e400}}"####;
    karo_records::features::testkit::review(&dir, text);
    assert_eq!(plan_rounds(&dir, "T14"), 2);
}

// The count over the whole file parsed: the reference that every shape below is held to.
fn plan_rounds_whole(feature_dir: &std::path::Path, task: &str) -> u64 {
    let doc = std::fs::read_to_string(karo_records::features::review_record::path(feature_dir))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    super::super::rounds_in(doc.as_ref(), task, None)
}

// Every shape the file can take - a wrong type at each level, duplicate keys, a truncated or trailing file - counts as the whole
// parse counts it.
#[test]
fn a_plan_round_count_is_the_whole_parse_s_on_every_shape() {
    let d = world("plan-shapes");
    let dir = d.join("specs/open/features/301-x");
    let stub = format!("### T48 {}", karo_os::plan_text::STUB_TITLE);
    let good = json!({"feature": "301-x", "blocks": {"### T14 D": "x"}, "block_reviews": [
        {"verdict": "CLEAR", "blocks": ["### T14 D"], "decisions": [{"id": "a"}]},
        {"verdict": "BLOCKED", "blocks": ["### T14 D", "### T48 D"], "tasks": ["T14"], "declared": {"a": [1, 2.5, null, true]}},
        {"verdict": "BLOCKED", "blocks": ["### T05, T14 (bundle)", stub]},
        {"verdict": "BLOCKED", "blocks": ["### T48 D"]}], "tasks": {"T14": {"rounds": 3}}})
    .to_string();
    let shapes = [
        good.clone(),
        good[..good.len() / 2].to_owned(),
        format!("{good} x"),
        String::new(),
        "not json".to_owned(),
        "[1, 2]".to_owned(),
        r#"{"block_reviews": 5}"#.to_owned(),
        r#"{"block_reviews": null}"#.to_owned(),
        r####"{"block_reviews": [5, {"verdict": "BLOCKED", "blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "BLOCKED", "blocks": "### T14 D"}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "BLOCKED", "blocks": [3, "### T14 D", null]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": ["CLEAR"], "blocks": ["### T14 D"]}, {"blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "CLEAR", "blocks": ["### T14 D"]}], "block_reviews": [{"verdict": "BLOCKED", "blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "CLEAR", "verdict": "BLOCKED", "blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "BLOCKED", "blocks": ["### T14 D"]}], "tasks": "####.to_owned(),
    ];
    for text in &shapes {
        karo_records::features::testkit::review(&dir, text);
        for task in ["T14", "T140", "T48", "T05"] {
            let (slim, whole) = (plan_rounds(&dir, task), plan_rounds_whole(&dir, task));
            assert_eq!(slim, whole, "{task} on {text}");
        }
    }
}

// A bundle's rounds: the reviews of its one heading, counted once, whichever member is named.
#[test]
fn a_bundle_s_plan_rounds_are_counted_once_under_any_member() {
    let d = world("plan-bundle");
    let dir = d.join("specs/open/features/301-x");
    let r = |v: &str, b: &str| json!({"verdict": v, "blocks": [b]});
    let reviews = json!({"block_reviews": [r("BLOCKED", "### T05, T06, T07 (bundle)"), r("BLOCKED", "### T05, T06, T07 Approach (checklist part A)"), r("BLOCKED", "### T06 D")]});
    karo_records::features::testkit::review(&dir, reviews.to_string());
    let lead = plan_rounds(&dir, "T05");
    assert_eq!(lead, 2);
    let member = plan_rounds(&dir, "T07");
    assert_eq!(member, 2);
    let own = plan_rounds(&dir, "T06");
    assert_eq!(own, 3);
}

#[test]
fn a_plan_blocked_twice_goes_to_the_arbiter_and_one_cleared_between_at_its_fifth_round() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
    let d = world("plancap");
    let dir = d.join("specs/open/features/301-x");
    let active = format!("[\"{}\", \"T14\"]", dir.display());
    let c = ctx(&d, NO_STALE, &active);
    let r = json!({"verdict": "BLOCKED", "blocks": ["### T14 D"]});
    karo_records::features::testkit::review(&dir, json!({"block_reviews": [r]}).to_string());
    let plan = "MODE 4: PLAN REVIEW of 2 block(s)";
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    // a second block in a row is the last (S2633), while a round that was CLEAR ends the run, whoever gave it
    karo_records::features::testkit::review(&dir, json!({"block_reviews": [r, r]}).to_string());
    assert!(refused(
        &spec(plan, &d, &c),
        "BLOCKED: round 3 of T14's plan review. Nothing"
    ));
    let clear = json!({"verdict": "CLEAR", "blocks": ["### T14 D"]});
    let settled = json!({"verdict": "CLEAR", "blocks": ["### T14 D"], "declared": "make decide"});
    for rows in [
        json!([r, clear, r]),
        json!([r, settled, clear, settled, r, settled]),
    ] {
        let doc = json!({ "block_reviews": rows });
        karo_records::features::testkit::review(&dir, doc.to_string());
        assert_eq!(spec(plan, &d, &c).rule, "other-mode", "{rows}");
    }
    let four = json!({"block_reviews": [r, r, r, r]});
    karo_records::features::testkit::review(&dir, four.to_string());
    let o = spec(plan, &d, &c);
    assert_eq!(o.rule, "plan-round-cap");
    assert!(
        refused(&o, "BLOCKED: round 5 of T14's plan review. Nothing")
            && refused(&o, "round:spec-fidelity|plan:301-x#T14@5")
    );
    let esc = spec(
        "MODE 4: PLAN REVIEW ARBITER_OK=\"the arbiter ruled it\"",
        &d,
        &c,
    );
    assert_eq!(
        (esc.event, esc.rule.as_str()),
        ("escaped", "plan-round-cap")
    );
    // sent to the twin, a held round is refused all the same and a ruled one goes to the reader, logged as the escape it is
    let twin = |prompt: &str| dispatch("spec-fidelity-verify", prompt, "", &d, &c).unwrap();
    let held = twin(plan);
    assert!(refused(&held, "BLOCKED: round 5 of T14's plan review"));
    let sent = twin("MODE 4: PLAN REVIEW ARBITER_OK=\"the arbiter ruled it\"");
    assert_eq!(
        (sent.event, sent.rule.as_str()),
        ("escaped", "plan-round-cap")
    );
    assert_eq!(rewritten(&sent)["subagent_type"], "spec-fidelity");
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@5:continue"]);
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    // A gate that fails, a null directory, an empty task or output that is not JSON holds nothing.
    let dir_s = dir.display().to_string();
    for (code, active) in [
        (1, format!("[\"{dir_s}\", \"T14\"]")),
        (0, "[null, \"T14\"]".to_owned()),
        (0, format!("[\"{dir_s}\", \"\"]")),
        (0, "not json".to_owned()),
    ] {
        ruled(&d, &[]);
        assert_eq!(
            spec(plan, &d, &ctx_ending(&d, NO_STALE, (code, &active))).rule,
            "other-mode"
        );
    }
}

// A section dispatch's round is that of the section it names, whatever the active task is; a named feature that is not in the
// clone falls back to the active task.
#[test]
fn a_section_dispatch_counts_the_section_it_names() {
    let d = world("plansection");
    let dir = d.join("specs/open/features/301-x");
    let other = format!("[\"{}\", \"T01\"]", dir.display());
    let c = ctx(&d, NO_STALE, &other);
    let r = json!({"verdict": "BLOCKED", "blocks": ["## T14 the toe"], "tasks": ["T14"]});
    karo_records::features::testkit::review(
        &dir,
        json!({"block_reviews": [r, r, r, r]}).to_string(),
    );
    let named = "MODE 4: PLAN REVIEW of one task's section - feature 301-x, task T14 (a decision preflight), on its bundle";
    let o = spec(named, &d, &c);
    assert_eq!(o.rule, "plan-round-cap");
    assert!(refused(
        &o,
        "make arbiter-bundle TRIGGER=\"round:spec-fidelity|plan:301-x#T14@5"
    ));
    let elsewhere = named.replace("301-x", "999-gone");
    assert_eq!(spec(&elsewhere, &d, &c).rule, "other-mode");
    // A block review names its feature and, in its bundle's directory, the tasks whose blocks it holds.
    let delta = |tasks: &str| {
        format!("MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan (feature 375 FR-043), on their bundle: read /tmp/karo-check/plan-301-x-blocks-{tasks}-0123abcd/MANIFEST.md and the files beside it")
    };
    let o = spec(&delta("T03-T14"), &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T14@5"));
    assert_eq!(spec(&delta("T03"), &d, &c).rule, "other-mode");
}

// A repair of a ticked task, its section `### T295 repair r437` in the open plan, counts its rounds from its own start. Counted
// with T295's four settled rounds, its first would be held as the fifth.
#[test]
fn a_repair_section_counts_its_rounds_from_its_own_start() {
    let d = world("planrepair");
    let dir = d.join("specs/open/features/301-x");
    let r = |v: &str, b: &[&str]| json!({"verdict": v, "blocks": b});
    let own = [
        "### T295 (the guard)",
        "### T295 Approach (checklist part A)",
    ];
    let rep = "### T295 repair r437 (batch lane-372: the audit register)";
    let write = |rows: &[Value]| {
        let doc = json!({ "block_reviews": rows });
        karo_records::features::testkit::review(&dir, doc.to_string());
    };
    let settled = [
        r("BLOCKED", &own),
        r("BLOCKED", &own),
        r("BLOCKED", &own),
        r("CLEAR", &own),
    ];
    write(&settled);
    let delta = "MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/karo-check/plan-301-x-blocks-T295-0123abcd/MANIFEST.md";
    let c = plain(&d);
    // The task's own section, no repair open: its four rounds hold the fifth.
    let o = spec(delta, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T295@5"));
    std::fs::write(dir.join("plan.md"), format!("# Plan\n\n{rep}\n\nWhat the repair did.\n\n### T295 Approach (checklist part A)\n\n- a\n")).unwrap();
    assert_eq!(spec(delta, &d, &c).rule, "other-mode");
    assert_eq!(plan_rounds(&dir, "T295"), 0);
    // its own rounds count from its first, an Approach block alone in a later one too
    let mut rows = settled.to_vec();
    rows.extend([r("BLOCKED", &[rep, own[1]]), r("BLOCKED", &[own[1]])]);
    write(&rows);
    assert_eq!(plan_rounds(&dir, "T295"), 2);
    rows.extend([r("BLOCKED", &[own[1]]), r("BLOCKED", &[own[1]])]);
    write(&rows);
    let o = spec(delta, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T295-r437@5"));
    // a later repair of the same task, its section after r437's: r450's own start, r437's rounds behind it
    let later = "### T295 repair r450 (batch lane-380)";
    std::fs::write(
        dir.join("plan.md"),
        format!("# Plan\n\n{rep}\n\nx\n\n{later}\n\ny\n"),
    )
    .unwrap();
    assert_eq!(plan_rounds(&dir, "T295"), 0);
    rows.push(r("CLEAR", &[later]));
    write(&rows);
    assert_eq!(plan_rounds(&dir, "T295"), 1);
    // r4370 is no round of r437
    std::fs::write(dir.join("plan.md"), format!("{rep}\n")).unwrap();
    write(&[r("BLOCKED", &["### T295 repair r4370 (other)"])]);
    assert_eq!(plan_rounds(&dir, "T295"), 0);
}

// Catches a ruling on a task's plan round, or on an earlier repair's, lifting the cap of a later repair of that task: a round
// of any 497 T40 repair past the cap went unheld after r637's `continue` on `T40@3` (S1029). A repair's own `continue` still lifts its own.
#[test]
fn a_repair_s_cap_is_lifted_by_its_own_ruling_alone() {
    let d = world("planrepairtrigger");
    let dir = d.join("specs/open/features/301-x");
    let c = plain(&d);
    let rep = "### T295 repair r450 (batch lane-380)";
    std::fs::write(dir.join("plan.md"), format!("# Plan\n\n{rep}\n\nx\n")).unwrap();
    let r = json!({"verdict": "BLOCKED", "blocks": [rep]});
    let doc = json!({ "block_reviews": [r, r, r, r] }).to_string();
    karo_records::features::testkit::review(&dir, doc);
    let delta = "MODE 4: PLAN REVIEW of 1 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/karo-check/plan-301-x-blocks-T295-0123abcd/MANIFEST.md";
    let on = |unit: &str| format!("round:spec-fidelity|plan:301-x#{unit}@5:continue");
    ruled(&d, &[&on("T295"), &on("T295-r437")]);
    let o = spec(delta, &d, &c);
    assert!(
        o.rule == "plan-round-cap" && refused(&o, "round:spec-fidelity|plan:301-x#T295-r450@5")
    );
    ruled(&d, &[&on("T295-r450")]);
    assert_eq!(spec(delta, &d, &c).rule, "other-mode");
}

// A block review that names several tasks reads the review record once, not once a task. Every task is still counted (the last
// is held), a missing file is read once and holds nothing, and a dispatch that names no task reads none.
#[test]
fn a_block_review_reads_the_review_file_once_for_all_its_tasks() {
    let d = world("planonce");
    let dir = d.join("specs/open/features/301-x");
    let reads = || super::super::READS.with(std::cell::Cell::get);
    let r = |b: &str| json!({"verdict": "BLOCKED", "blocks": [b]});
    let reviews = json!({"block_reviews": [r("### T03 D"), r("### T14 D"), r("### T14 A"), r("### T14 D"), r("### T14 A")]});
    karo_records::features::testkit::review(&dir, reviews.to_string());
    let delta = |tasks: &str| {
        format!("MODE 4: PLAN REVIEW of 4 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/karo-check/plan-301-x-blocks-{tasks}-0123abcd/MANIFEST.md")
    };
    let c = plain(&d);
    let before = reads();
    let o = spec(&delta("T01-T02-T03-T14"), &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T14@5"));
    assert_eq!(reads() - before, 1);
    std::fs::remove_file(karo_records::features::review_record::path(&dir)).unwrap();
    let before = reads();
    assert_eq!(spec(&delta("T01-T02-T03-T14"), &d, &c).rule, "other-mode");
    assert_eq!(reads() - before, 1);
    let before = reads();
    let none = format!("[\"{}\", \"\"]", dir.display());
    assert_eq!(
        spec("MODE 4: PLAN REVIEW", &d, &ctx(&d, NO_STALE, &none)).rule,
        "other-mode"
    );
    assert_eq!(reads(), before);
}

// A section reviewed CLEAR, BLOCKED, CLEAR, CLEAR after the arbiter's accept of its stub has its fifth round held; were
// each CLEAR to restart the count, it would not be. A task section's own rounds count through a CLEAR, back to its stub or
// the arbiter's accept; a block review that names other tasks' sections still counts back to the CLEAR alone.
#[test]
fn t87_s_five_rounds_count_through_their_clears() {
    let d = world("plan-t87");
    let dir = d.join("specs/open/features/301-x");
    let other = format!("[\"{}\", \"T01\"]", dir.display());
    let c = ctx(&d, NO_STALE, &other);
    let stub = format!("### T87 {}", karo_os::plan_text::STUB_TITLE);
    let accept = json!({"verdict": "CLEAR", "declared": "round-arbiter", "tasks": ["T79"], "blocks": ["### T79 D", stub, "### T87 Approach (checklist part A)"]});
    let own = |v: &str| json!({"verdict": v, "blocks": ["## Decisions", "### T87 (make-only refused a guard file's name)", "### T87 Approach (checklist part A)"]});
    let rounds = [own("CLEAR"), own("BLOCKED"), own("CLEAR"), own("CLEAR")];
    let named = "MODE 4: PLAN REVIEW of one task's section - feature 301-x, task T87 (a decision preflight), on its bundle";
    for (n, want) in [(1, "other-mode"), (3, "other-mode"), (4, "plan-round-cap")] {
        let mut rows = vec![accept.clone()];
        rows.extend(rounds[..n].iter().cloned());
        karo_records::features::testkit::review(&dir, json!({"block_reviews": rows}).to_string());
        let o = spec(named, &d, &c);
        assert_eq!(o.rule, want, "round {}", n + 1);
        assert!(n < 4 || refused(&o, &format!("round:spec-fidelity|plan:301-x#T87@{}", n + 1)));
    }
    assert_eq!(plan_rounds(&dir, "T87"), 4);
    // the arbiter's accept ends the count as the stub does; a plan-wide review's CLEAR still ends it for the tasks it names together
    let after = json!({"verdict": "CLEAR", "declared": "round-arbiter", "tasks": ["T87"], "blocks": ["### T87 (make-only refused a guard file's name)"]});
    let wide = |v: &str| json!({"verdict": v, "blocks": ["### T14 D", "### T87 (make-only refused a guard file's name)"]});
    let rows = json!({"block_reviews": [accept, own("CLEAR"), own("BLOCKED"), after, own("CLEAR"), wide("BLOCKED"), wide("CLEAR"), wide("BLOCKED")]});
    karo_records::features::testkit::review(&dir, rows.to_string());
    assert_eq!((plan_rounds(&dir, "T87"), plan_rounds(&dir, "T14")), (1, 1));
}

const FULL: &str =
    "MODE 2 of specs/open/features/301-x REVIEW_ROUND_OK=\"restructured, read it whole\"";

#[test]
fn a_full_reading_past_the_cap_waits_for_the_arbiter() {
    // Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
    // Asserts LATER_ROUND_READS_DIFF.full_read_escapes.
    let d = world("full-cap");
    let c = plain(&d);
    let round = || std::fs::read_to_string(round_file(&d, "301-x")).unwrap();
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    std::fs::write(round_file(&d, "301-x"), "4\n").unwrap();
    // A full reading is a round of its pass, so a run of them reaches the cap.
    let o = spec(FULL, &d, &c);
    assert_eq!((o.event, o.rule.as_str()), ("escaped", "review-round-ok"));
    assert_eq!(round(), "5\n");
    let o = spec(FULL, &d, &c);
    assert_eq!(o.rule, "spec-round-cap");
    assert!(refused(
        &o,
        "make arbiter-bundle TRIGGER=\"round:spec-fidelity|301-x#1@6"
    ));
    assert_eq!(round(), "5\n");
    // The cap's own escape opens it, and the dispatch still goes out as written.
    let both = format!("{FULL} ARBITER_OK=\"the fixture cannot build it\"");
    let o = spec(&both, &d, &c);
    assert_eq!(o.rule, "review-round-ok");
    assert!(o.detail.contains("read it whole") && o.detail.contains("ARBITER_OK: the fixture"));
    assert!(o.detail.contains("[301-x round 6]"));
    assert!(rewrite_of(&o).is_none());
    assert_eq!(round(), "6\n");
    // One ruling to continue lifts the cap by one full reading, not by any number of them.
    std::fs::write(round_file(&d, "301-x"), "5\n").unwrap();
    ruled(&d, &["round:spec-fidelity|301-x#1@6:continue"]);
    assert_eq!(spec(FULL, &d, &c).rule, "review-round-ok");
    assert_eq!(spec(FULL, &d, &c).rule, "spec-round-cap");
}

#[test]
fn a_full_reading_is_searched_for_old_values_first() {
    // Asserts STALE_TERMS_SEARCHED.searched_before_sent.
    // Asserts STALE_TERMS_SEARCHED.reason_passes.
    let d = world("full-stale");
    let c = ctx(&d, "2 1\nthe rendered lines", NO_ACTIVE);
    // Nothing stands to compare a first reading with, so it is not searched.
    assert_eq!(spec(FULL, &d, &c).rule, "review-round-ok");
    let o = spec(FULL, &d, &c);
    assert_eq!(o.rule, "stale-terms");
    assert!(refused(&o, "the rendered lines"));
    let round = std::fs::read_to_string(round_file(&d, "301-x")).unwrap();
    assert_eq!(round, "1\n");
    let both = format!("{FULL} STALE_TERMS_OK=\"it describes the proposal\"");
    let o = spec(&both, &d, &c);
    assert_eq!(o.rule, "review-round-ok");
    assert!(o
        .detail
        .contains("STALE_TERMS_OK: it describes the proposal"));
}

// Would catch the review of a process rule alone sent for a third round with no ruling, as S1154's was for a sixth on 2026-12-26; its rounds
// counted against the plan review of the same task, or that review's against it; and a ruling on the one lifting the cap of the other.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
#[test]
fn a_rule_judged_alone_is_held_at_the_cap_by_its_own_rounds() {
    let d = world("rule-alone");
    let c = plain(&d);
    let dir = d.join("specs/open/features/301-x");
    let rule = |sha: &str| json!({"task": "T14", "by": "spec-fidelity", "answers_sha256": sha, "blocked": ["Attempts"], "alone": true, "decisions": [{"id": "x"}]});
    let plan = json!({"verdict": "BLOCKED", "blocks": ["### T14 D"]});
    let keep = |plans: &[&Value], rules: &[Value]| {
        let doc = json!({"block_reviews": plans, "rule_rounds": rules, "tasks": {}});
        karo_records::features::testkit::review(&dir, doc.to_string());
    };
    let asked = "MODE 4: PLAN REVIEW of one task's section - feature 301-x, task T14";
    let alone = format!("{asked} (its process rule alone, 529 FR-010), on its bundle");
    let whole = format!("{asked} (a decision preflight, feature 375 FR-003a), on its bundle");
    keep(&[&plan, &plan, &plan, &plan], &[rule("a")]);
    assert_eq!(spec(&alone, &d, &c).rule, "other-mode");
    assert_eq!(spec(&whole, &d, &c).rule, "plan-round-cap");
    keep(&[&plan], &[rule("a"), rule("b")]);
    let held = spec(&alone, &d, &c);
    assert_eq!(held.rule, "plan-round-cap");
    assert!(refused(
        &held,
        "BLOCKED: round 3 of the review of T14's process rule. Nothing was dispatched."
    ));
    let trigger = "round:spec-fidelity|plan:301-x#T14-rule@3";
    assert!(refused(&held, trigger));
    assert_eq!(spec(&whole, &d, &c).rule, "other-mode");
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@5:continue"]);
    assert_eq!(spec(&alone, &d, &c).rule, "plan-round-cap");
    // the agent that judges it since S2592 is held by the same count
    let input = json!({"cwd": d, "tool_input": {"subagent_type": "rule-check", "prompt": alone}});
    let own = verdict(&input, "Agent", &d.to_string_lossy(), &c).unwrap();
    assert_eq!(own.rule, "plan-round-cap");
    let input = json!({"cwd": d, "tool_input": {"subagent_type": "plan-review", "prompt": alone}});
    let own = verdict(&input, "Agent", &d.to_string_lossy(), &c).unwrap();
    assert_eq!(own.rule, "plan-round-cap");
    ruled(&d, &[&format!("{trigger}:continue")]);
    assert_eq!(spec(&alone, &d, &c).rule, "other-mode");
}

// Would catch a section put back to a text already judged sent on to the plan reviewer until the fifth round, or a section whose texts only
// move on, or one judged twice on the same text, held before it.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
#[test]
fn a_section_put_back_to_a_judged_text_goes_to_the_arbiter_before_the_cap() {
    let d = world("textback");
    let c = plain(&d);
    let dir = d.join("specs/open/features/301-x");
    let named = "MODE 4: PLAN REVIEW of one task's section - feature 301-x, task T14 (a decision preflight), on its bundle";
    let after = |texts: &[&str]| {
        let row = |t: &&str| json!({"verdict": "CLEAR", "blocks": ["### T14 D"], "text_sha256": t});
        let rows: Vec<Value> = texts.iter().map(row).collect();
        let doc = json!({ "block_reviews": rows });
        karo_records::features::testkit::review(&dir, doc.to_string());
        spec(named, &d, &c)
    };
    for on in [
        &["a", "b", "c"][..],
        &["a", "b", "b"],
        &["", "b", ""],
        &["a", "a"],
    ] {
        assert_eq!(after(on).rule, "other-mode", "{on:?}");
    }
    let held = after(&["a", "b", "a"]);
    assert_eq!(held.rule, "plan-round-cap");
    assert!(refused(
        &held,
        "BLOCKED: round 4 of T14's plan review, its text back to one an earlier round judged. Nothing was dispatched."
    ));
    // a ruling on another round leaves it held, its own lets it go
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@3:continue"]);
    assert_eq!(after(&["a", "b", "a"]).rule, "plan-round-cap");
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@4:continue"]);
    assert_eq!(after(&["a", "b", "a"]).rule, "other-mode");
}
