// `COORDINATOR_ONLY_ORCHESTRATES.other_writes` THE SESSION'S OWN RECORDS (483 T64): a feature's builders' queue and a
// conversion's run figures, which the filing and the conversion procedure name the session the writer of.

use super::{bash, edit, refused, world};

// 483 T64: 215 of the 462 escapes of 2026-12-12..21 were the session's own records (483 T10's run,
// `docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/results/2026-12-21T10-37-27Z/`), among them queue lines and
// citation-trial figures, each a COORDINATOR_EDIT_OK; they pass bare now, by the Edit tool and the shell, while a file beside
// them in the same folders stays a builder's.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
#[test]
fn the_sessions_queue_and_trial_figures_pass_bare() {
    let (_dir, clone) = world("records");
    for own in [
        "specs/485-x/queue.txt",
        "docs/process/audits/citation-trials.md",
        "docs/process/audits/citation-trials/500-T58.md",
        "docs/records/measurements/2026-12-15/citation-trials/NO_POLLING.md",
    ] {
        assert!(edit(&clone, own).is_empty(), "{own}");
        assert!(
            bash(&clone, &format!("echo x >> {own}")).is_empty(),
            "{own}"
        );
    }
    assert!(bash(
        &clone,
        "sed -i 's/waits=-/waits=T23/' specs/485-x/queue.txt"
    )
    .is_empty());
    for other in [
        "docs/process/audits/other-trials.tsv",
        "docs/records/measurements/2026-12-15/other/results.json",
        "specs/485-x/gm-review.jsonl",
        "specs/495-x/arbiter.jsonl",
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
    assert!(refused(&got, "request.md and queue.txt"), "{got:?}");
    assert!(
        refused(&got, "a conversion's citation-trials figures"),
        "{got:?}"
    );
}
