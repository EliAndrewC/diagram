// 459, withdrawn on the GM's word with no task, was held for a report of work never done, under a line that opened by naming a verdict it
// did not owe. Would catch either again.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{holds_task, with_task, World, FAITHFUL_SPEC, UNSET};

// Whether `staging`'s tip holds `rel`.
fn on_staging(w: &World, rel: &str) -> bool {
    git(&w.root, &["ls-tree", "--name-only", STAGING, "--", rel]).trim() == rel
}

// Asserts FEATURE_CLOSES_WITH_REPORT.withdrawn_unbuilt.
// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_feature_withdrawn_with_no_task_is_filed_on_the_gm_s_words_alone() {
    const DIR: &str = "specs/closed/features/459-m";
    let w = World::new("file-staged-held-withdrawn", UNSET);
    let spec = FAITHFUL_SPEC.replacen("**Status**: Draft", "**Status**: Withdrawn 2026-12-25", 1);
    assert!(spec.contains("Withdrawn"));
    put(&w.root, &format!("{DIR}/spec.md"), &spec);
    put(&w.root, &format!("{DIR}/request.md"), "# Request\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "459: withdrawn"]);
    with_task(&w.root, "T10");
    let said = file(&w.root, "file it", &super::own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(holds_task(&w.root, STAGING, "T10"));
    assert!(!on_staging(&w, &format!("{DIR}/spec.md")));
    let line = "file-staged: held back, not filed: specs/closed/features/459-m (it may not close: 459-m is withdrawn and its request.md quotes no words of the GM's";
    assert!(said.stdout.contains(line), "{}", said.stdout);
    assert!(!said.stdout.contains("FAITHFUL"), "{}", said.stdout);
    // his words written there: filed, with no report
    put(
        &w.root,
        &format!("{DIR}/request.md"),
        "# Request\n\n> 459 looks invalid\n",
    );
    git(&w.root, &["commit", "-qam", "459: his words"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, &format!("{DIR}/spec.md")));
}
