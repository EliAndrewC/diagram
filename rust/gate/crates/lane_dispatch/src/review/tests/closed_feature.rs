// A carried finding whose change's feature takes no task (closed, or none of that number) is filed as a standalone task, and one whose
// feature is open stays with it. Filed under the closed one, `make task-add` would refuse it and the finding would stay red, no task its.

use std::cell::RefCell;
use std::path::Path;

use karo_gate_core::ci::fixtures::{put, scratch};
use karo_gate_reviews::reviews::tier_review::{self, Change};

// Asserts EDGE_FINDING_CARRIED_AS_TASK.closed_to_standalone.
#[test]
fn a_finding_on_a_closed_feature_s_change_is_filed_as_a_standalone_task() {
    let dir = scratch("tier-review-closed-feature");
    let common = dir.path();
    let feature = |at: &str, status: &str| {
        put(common, &format!("specs/{at}/tasks.md"), "# Tasks\n");
        let spec = format!("# X\n\n**Status**: {status}\n");
        put(common, &format!("specs/{at}/spec.md"), &spec);
    };
    feature("open/features/461-x", "Open");
    for closed in ["464", "468", "477"] {
        feature(&format!("closed/features/{closed}-x"), "Done 2026-12-18");
    }
    // the last names a lane repair's holder, which is no feature
    let on = ["461", "464", "468", "477", "", "main"];
    let changes: Vec<Change> = on
        .iter()
        .enumerate()
        .map(|(i, f)| Change {
            commit: format!("{i}aaaaa"),
            feature: (*f).to_owned(),
            tasks: vec!["T1".to_owned()],
        })
        .collect();
    let finding =
        |i: usize| format!("FINDING {i}aaaaa | scope | dependent: no | occurred: no | wrong {i}\n");
    let review: String = (0..on.len()).map(finding).collect();
    let review = format!("{review}VERDICT: FINDINGS\n");
    tier_review::record(common, "t", "b1", &changes, &review).unwrap();
    let open = |i: usize| format!("OPEN f{i} | stops: no | left\n");
    let left: String = (1..=on.len()).map(open).collect();
    let check = common.join("c1");
    std::fs::write(&check, format!("{left}VERDICT: FINDINGS\nSTOPS: no\n")).unwrap();
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, _: &str, _: &[String]| {
        asked.borrow_mut().push(f.to_owned());
        Ok(crate::review::Filed::bare("S9"))
    };
    let (said, code) =
        crate::review::carry::fixed((common, common), "u", "b1", "fff999", &check, &file).unwrap();
    assert_eq!(code, 0, "{said}");
    let alone = "standalone";
    assert_eq!(
        asked.into_inner(),
        ["461", alone, alone, alone, alone, alone]
    );
    assert!(
        said.contains("  carried: f2 filed as standalone S9\n"),
        "{said}"
    );
}
