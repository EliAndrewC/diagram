// A tick honors the review tier its task was briefed at, so that a switch of the tier does not ask a plan review that the task's brief told
// its builder not to ask.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use serde_json::json;

use super::super::{checks, refusal::Section};
use super::words;
use crate::tests::{env_of, held_repo, root_of};

const UNREVIEWED: &str = "plan decisions have no current CLEAR review";

// At review-tier builder, a task ticks with no plan review where its last brief line in the pool's log carries a tier past the builder's,
// or carries no tier and was written before the first builder-tier brief. One with no tier from that brief on was briefed at builder. One
// briefed at builder is asked it, and one never briefed is asked as the tier in force says. The last brief naming the task decides, so a
// task briefed twice across the switch is judged by its later brief. A bundle's brief (`9001 T08,T09`) names each of its tasks; another
// feature's brief of the same task id names none of this one's.
#[test]
fn a_tick_asks_the_plan_review_only_of_a_task_briefed_at_builder() {
    let dir = held_repo("briefed-tier");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let tasks = "- [ ] T05 a\n- [ ] T06 b\n- [ ] T07 c\n- [ ] T08 d\n- [ ] T09 e\n- [ ] T10 f\n- [ ] T11 g\n- [ ] T13 h\n- [ ] T12 left open\n";
    task_files(&root.join("specs/open/features/9001-x"), tasks);
    put(&root, "specs/open/features/9001-x/plan.md", "# plan\n");
    crate::tests::at_tier(&root, "builder");
    let brief = |detail: &str, tier: Option<&str>| {
        let mut line = json!({"utc": "2026-12-09T14:00:00Z", "event": "brief", "tree": "/w/b1", "detail": detail, "kind": "fix", "reuse": "fresh"});
        if let Some(t) = tier {
            line["tier"] = json!(t);
        }
        line.to_string()
    };
    let log = [
        brief("9001 T05", None),
        brief("9001 T06", Some("builder")),
        brief("9001 T07", Some("staged-to-develop")),
        brief("9001 T08,T09", None),
        // T10 briefed before the switch, then again after it: the later brief decides
        brief("9001 T10", None),
        brief("9001 T10", Some("builder")),
        // T11's only brief is another feature's
        brief("9002 T11", None),
        // T13 briefed with no tier recorded, but from the first builder-tier brief on: briefed at builder
        brief("9001 T13", None).replace("2026-12-09T14:00:00Z", "2026-12-09T14:48:38Z"),
        json!({"event": "done", "tree": "/w/b1", "detail": "9001 T06"}).to_string(),
    ]
    .join("\n");
    put(
        &root,
        &format!(".git/{}", karo_text::names::POOL_LOG),
        &(log + "\n"),
    );
    let env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let asked = |task: &str| {
        checks(&root, &d, "n", &words(&[task]), false, &env, Section::Owed)
            .unwrap()
            .remove(0)
            .refusal
    };
    for passes in ["T05", "T07", "T08", "T09"] {
        let got = asked(passes);
        let asks = got.contains(UNREVIEWED) || got.contains("Approach");
        assert!(!asks, "{passes}: {got}");
    }
    for owes in ["T06", "T10", "T11", "T13"] {
        assert!(asked(owes).contains(UNREVIEWED), "{owes}");
    }
}
