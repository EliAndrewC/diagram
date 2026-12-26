// `COORDINATOR_ONLY_ORCHESTRATES.other_writes`, the session's own records: a feature's tasks and a conversion's run
// figures, which the filing and the conversion procedure name the session the writer of.

use super::{bash, edit, refused, world};

// Task lines and citation-trial figures pass bare, by the Edit tool and the shell, so that the session's own records need no
// `COORDINATOR_EDIT_OK`, while a file beside them in the same folders stays a builder's.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
#[test]
fn the_sessions_own_records_and_trial_figures_pass_bare() {
    let (_dir, clone) = world("records");
    for own in [
        "specs/open/features/485-x/request.md",
        "docs/process/audits/citation-trials.md",
        "docs/process/audits/citation-trials/500-T58.md",
        "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/NO_POLLING.md",
    ] {
        assert!(edit(&clone, own).is_empty(), "{own}");
        assert!(
            bash(&clone, &format!("echo x >> {own}")).is_empty(),
            "{own}"
        );
    }
    assert!(bash(
        &clone,
        "sed -i 's/one/two/' specs/open/features/485-x/tasks.md"
    )
    .is_empty());
    for other in [
        "docs/process/audits/other-trials.tsv",
        "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/other/results.json",
        "specs/open/features/485-x/gm-review.jsonl",
        "specs/open/features/495-x/arbiter.jsonl",
    ] {
        let got = edit(&clone, other);
        assert!(
            refused(
                &got,
                &format!("BLOCKED: {other} - the coordinating session writes only")
            ),
            "{got:?}"
        );
    }
    let got = edit(&clone, "docs/process/audits/other-trials.tsv");
    assert!(refused(&got, "tasks.md and request.md"), "{got:?}");
    assert!(
        refused(&got, "a conversion's citation-trials figures"),
        "{got:?}"
    );
}
