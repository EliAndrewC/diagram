// 485 T04 (plan D5): a task whose procedure replaces the plan review is held at the tick on its close-out record at every review
// tier - past the builder's the plan gate is not asked, so its close-out is asked by itself - and put off at a hand-in
// (`Section::Closing`, and `Section::HandIn` for a hand-in mixing it with a default task, 485 T77); once `make procedure-close`
// writes its row the tick passes it.

use l7r_gate_core::ci::fixtures::put;
use serde_json::json;

use super::super::{checks, refusal::Section};
use super::words;
use crate::tests::{env_of, repo, root_of};

const OWED: &str =
    "T06 runs procedure conv, which replaces the plan review: its close-out is unrecorded";

// RED FIRST: at review-tier `develop-to-main` and `builder` alike the tick of an unrecorded procedure task names its close-out; a
// hand-in's ask puts it off; the record lets it through.
#[test]
fn a_procedure_task_s_tick_asks_its_close_out_at_every_tier() {
    let dir = repo("procedure-tick");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n",
    );
    put(&root, "specs/9001-x/plan.md", "# plan\n");
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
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
    put(&root, "specs/9001-x/plan-review.json", &row.to_string());
    for tier in ["develop-to-main", "builder"] {
        crate::tests::at_tier(&root, tier);
        let got = asked(Section::Owed);
        assert!(!got.contains("procedure"), "{tier}: {got}");
    }
}

// 485 T80 (process-drift DRIFTED on `refusal`@2, PLAN_REVIEWED_BEFORE_TICK's `escape_when_held`): PLAN_REVIEW_OK opens a procedure
// task's `procedure-close-owed` at the tick as any row the gate holds, recorded - a bare token refused for its reason, a reason
// honored and written to the bypass records with the hold.
#[test]
fn plan_review_ok_opens_a_procedure_task_s_close_out_at_the_tick_recorded() {
    let dir = repo("procedure-escape");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n",
    );
    put(&root, "specs/9001-x/plan.md", "# plan\n");
    let tree = root.to_string_lossy();
    let asked = |escaped: &str| {
        let env = env_of(&[("L7R_GATE_TREE", &tree), ("PLAN_REVIEW_OK", escaped)]);
        checks(&root, &d, "n", &words(&["T06"]), false, &env, Section::Owed)
            .unwrap()
            .remove(0)
            .refusal
    };
    crate::tests::at_tier(&root, "builder");
    assert!(asked("x").contains("needs a REASON"));
    let got = asked("the close-out ran by hand already");
    assert!(got.is_empty(), "{got}");
    let records = std::fs::read_dir(l7r_records::records::log_dir(&root, "bypass-log"))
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

// RED FIRST (485 T102): a task built inside a procedure task's section closes on the host's close-out row, its stand-in for a CLEAR
// section verdict - 485 T35, built inside 485 T64's, was refused at the tick on 2026-12-15 for T64's missing CLEAR. Before the
// row both are held on T64's close-out alone, never a CLEAR verdict; a hand-in asks neither; the row lets both through.
#[test]
fn a_task_built_inside_a_procedure_task_closes_on_its_close_out_row() {
    let dir = repo("procedure-host");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T06 [procedure: conv] b\n- [ ] T07 c\n- [ ] T08 left open\n",
    );
    let stub = l7r_gate_plan::plan::template::stubs("T07")[1].clone();
    let plan = format!(
        "# plan\n\n## T06 the conversion\n\nBuilt here: T07 - the half it absorbed\n\n{stub}"
    );
    put(&root, "specs/9001-x/plan.md", &plan);
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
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
    put(&root, "specs/9001-x/plan-review.json", &row.to_string());
    let through = asked(Section::Owed);
    assert!(through.iter().all(String::is_empty), "{through:?}");
}
