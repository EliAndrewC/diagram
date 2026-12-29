// A task whose procedure replaces the plan review is held at the tick on its close-out record at every review tier: past the builder's tier
// the plan gate is not asked, so the close-out is asked by itself. It is put off at a hand-in (`Section::Closing`, and `Section::HandIn`
// for a hand-in mixing it with a default task). Once `make procedure-close` writes its row the tick passes it.

use karo_gate_core::ci::fixtures::task_files;
use karo_gate_core::ci::fixtures::{plan_files, put};
use serde_json::json;

use super::super::{checks, refusal::Section};
use super::words;
use crate::tests::{env_of, held_repo, root_of};

const OWED: &str =
    "T06 runs procedure conv, which replaces the plan review: its close-out is unrecorded";

// At review-tier `develop-to-main` and `builder` alike the tick of an unrecorded procedure task names its close-out; a hand-in's ask puts
// it off; the record lets it through.
#[test]
fn a_procedure_task_s_tick_asks_its_close_out_at_every_tier() {
    let dir = held_repo("procedure-tick");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n",
    );
    plan_files(&root.join("specs/open/features/9001-x"), "# plan\n");
    let env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let asked = |section: Section| {
        checks(&root, &d, "n", &words(&["T06"]), false, &env, section)
            .unwrap()
            .remove(0)
            .refusal
    };
    for tier in ["develop-to-main", "builder"] {
        crate::tests::at_tier(&root, tier);
        let got = asked(Section::Owed);
        let owed = got.contains(OWED) && got.contains("make procedure-close F=9001 T=T06");
        assert!(owed, "{tier}: {got}");
        assert!(!asked(Section::Closing).contains("procedure"), "{tier}");
        assert!(!asked(Section::HandIn).contains("procedure"), "{tier}");
    }
    let row = json!({"tasks": {"T06": {"verdict": "CLEAR", "as": "procedure"}}});
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &row.to_string(),
    );
    for tier in ["develop-to-main", "builder"] {
        crate::tests::at_tier(&root, tier);
        let got = asked(Section::Owed);
        assert!(!got.contains("procedure"), "{tier}: {got}");
    }
}

// PLAN_REVIEW_OK opens a procedure task's `procedure-close-owed` at the tick as it opens any row the gate holds: a bare token is refused
// for its reason, and a reason is honored and written to the bypass records with the hold.
#[test]
fn plan_review_ok_opens_a_procedure_task_s_close_out_at_the_tick_recorded() {
    let dir = held_repo("procedure-escape");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n",
    );
    plan_files(&root.join("specs/open/features/9001-x"), "# plan\n");
    let tree = root.to_string_lossy();
    let asked = |escaped: &str| {
        let env = env_of(&[("KARO_GATE_TREE", &tree), ("PLAN_REVIEW_OK", escaped)]);
        checks(&root, &d, "n", &words(&["T06"]), false, &env, Section::Owed)
            .unwrap()
            .remove(0)
            .refusal
    };
    crate::tests::at_tier(&root, "builder");
    assert!(asked("x").contains("needs a REASON"));
    let got = asked("the close-out ran by hand already");
    assert!(got.is_empty(), "{got}");
    let records = std::fs::read_dir(karo_records::records::log_dir(&root, "bypass-log"))
        .unwrap()
        .flatten()
        .flat_map(|month| std::fs::read_dir(month.path()).unwrap().flatten())
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 1, "{records:?}");
    let record = &records[0];
    assert!(
        record.contains("procedure-close-owed") && record.contains("the close-out ran by hand"),
        "{record}"
    );
}

// A task built inside a procedure task's section closes on the host's close-out row, its stand-in for the CLEAR section verdict that a
// procedure task never has. Before the row both are held on T06's close-out alone, never on a CLEAR verdict; a hand-in asks neither; the
// row lets both through.
#[test]
fn a_task_built_inside_a_procedure_task_closes_on_its_close_out_row() {
    let dir = held_repo("procedure-host");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n- [ ] T08 left open\n",
    );
    let stub = karo_gate_plan::plan::template::stubs("T07")[1].clone();
    let plan = format!(
        "# plan\n\n## T06 the conversion\n\nBuilt here: T07 - the half it absorbed\n\n{stub}"
    );
    plan_files(&root.join("specs/open/features/9001-x"), &plan);
    let env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let asked = |section: Section| {
        checks(
            &root,
            &d,
            "n",
            &words(&["T06", "T07"]),
            false,
            &env,
            section,
        )
        .unwrap()
        .into_iter()
        .map(|c| c.refusal)
        .collect::<Vec<_>>()
    };
    crate::tests::at_tier(&root, "builder");
    let held = asked(Section::Owed);
    let host_said = held
        .iter()
        .all(|r| r.contains(OWED) && !r.contains("CLEAR"));
    assert!(host_said, "{held:?}");
    let handed = asked(Section::HandIn);
    assert!(handed.iter().all(String::is_empty), "{handed:?}");
    let row = json!({"tasks": {"T06": {"verdict": "CLEAR", "as": "procedure"}}});
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &row.to_string(),
    );
    let through = asked(Section::Owed);
    assert!(through.iter().all(String::is_empty), "{through:?}");
}

// A task that a procedure task's hand-in built under ALSO=, its box left open as the hand-in leaves its host's for the close-out, is ticked
// by `make tick` of the host, after it, as built inside it. Both are held before the host's close-out row and ticked once the row stands. A
// carried task whose own section was filled is refused after the host's tick, named, exit 2; one already ticked is passed over.
#[test]
fn make_tick_of_a_procedure_host_ticks_what_its_hand_in_built_with_also() {
    let dir = held_repo("procedure-also");
    let root = root_of(&dir);
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n- [ ] T08 d\n- [ ] T09 e\n- [x] T10 f\n",
    );
    let stub = karo_gate_plan::plan::template::stubs("T07")[1].clone();
    let filled = "### T09 (its own)\n\n- **Approach**: decided apart.\n\n";
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &format!("# plan\n\n{stub}{filled}"),
    );
    let done = [
        r#"{"event":"done","detail":"9001 T06","commit":"a","also":["T07","T10"]}"#,
        r#"{"event":"done","detail":"9001 T08","commit":"b","also":["T09"]}"#,
    ];
    put(
        &root,
        &format!(".git/{}", karo_text::names::POOL_LOG),
        &(done.join("\n") + "\n"),
    );
    crate::tests::at_tier(&root, "builder");
    let env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let held = super::super::cli_with(&words(&["9001", "T06", "n"]), &root, &env);
    assert_eq!(held.code, 2, "{}", held.stdout);
    let open = |t: &str| {
        let text =
            karo_records::features::tasks::all_text(&root.join("specs/open/features/9001-x"))
                .unwrap();
        !karo_records::features::tasks::archived(&text, t)
    };
    assert!(open("T06") && open("T07"));
    let row = json!({"tasks": {"T06": {"verdict": "CLEAR", "as": "procedure"}}});
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &row.to_string(),
    );
    let got = super::super::cli_with(&words(&["9001", "T06", "n"]), &root, &env);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let ticked = !open("T06") && !open("T07") && open("T08");
    assert!(ticked, "{}", got.stdout);
    let text =
        karo_records::features::tasks::all_text(&root.join("specs/open/features/9001-x")).unwrap();
    assert!(text.contains("built inside T06"), "{text}");
    // the carried task's own section filled: refused after its host's tick, the host ticked
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T08 [procedure: conv] d\n- [ ] T09 e\n",
    );
    let rows = json!({"tasks": {"T06": {"verdict": "CLEAR", "as": "procedure"}, "T08": {"verdict": "CLEAR", "as": "procedure"}}});
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &rows.to_string(),
    );
    let refused = super::super::cli_with(&words(&["9001", "T08", "n"]), &root, &env);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    let said = format!("{}{}", refused.stdout, refused.stderr);
    let named = said.contains("T08 stands ticked; T09") && !open("T08") && open("T09");
    assert!(named, "{said}");
}

// `make tick` of a conversion closed out elsewhere (the rollout's script) ticks its open close-out task after it, on the row `make
// procedure-close` wrote for both, so nothing is left to offer.
#[test]
fn make_tick_of_a_conversion_ticks_its_close_out_task_after_it() {
    let dir = held_repo("procedure-closing");
    let root = root_of(&dir);
    for name in ["conv", "close-out"] {
        put(&root, &format!("docs/process/procedures/{name}.md"), "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    }
    let own = karo_records::procedure::close_out::title("9001", "T06", "X_Y");
    task_files(
        &root.join("specs/open/features/9001-x"),
        &format!("- [ ] T06 [procedure: conv] b\n- [ ] T07 {own}\n- [ ] T08 d\n"),
    );
    let row = json!({"verdict": "CLEAR", "as": "procedure"});
    let rows = json!({"tasks": {"T06": row, "T07": row}});
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &rows.to_string(),
    );
    crate::tests::at_tier(&root, "builder");
    let env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let got = super::super::cli_with(&words(&["9001", "T06", "n"]), &root, &env);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let text =
        karo_records::features::tasks::all_text(&root.join("specs/open/features/9001-x")).unwrap();
    let ticked = |t: &str| karo_records::features::tasks::archived(&text, t);
    assert!(ticked("T06") && ticked("T07") && !ticked("T08"), "{text}");
    assert!(text.contains("T06 closed out, ticked after it"), "{text}");
}

// Would catch: a task ticked with a question of its lists unanswered, at a review tier that asks no plan section too; and a build half,
// whose closing half answers, held for them.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
#[test]
fn a_task_s_unanswered_questions_hold_its_tick_at_every_tier() {
    let dir = held_repo("questions-tick");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T06 b\n");
    let list = "# plan\n\n### T06 Questions: Lane, new (docs/process/question-lists/lane.md)\n\n1. **Is it asked for?**\n   - **Answer**: Yes.\n";
    plan_files(&root.join("specs/open/features/9001-x"), list);
    let env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let asked = |section: Section| {
        checks(&root, &d, "n", &words(&["T06"]), false, &env, section)
            .unwrap()
            .remove(0)
            .refusal
    };
    let held = "T06's questions are not all answered - Lane: 1 names nothing that can be looked up";
    for tier in ["develop-to-main", "builder"] {
        crate::tests::at_tier(&root, tier);
        for section in [Section::Owed, Section::HandIn] {
            let got = asked(section);
            assert!(got.contains(held), "{tier}: {got}");
        }
        assert!(!asked(Section::Closing).contains("questions"), "{tier}");
    }
}
