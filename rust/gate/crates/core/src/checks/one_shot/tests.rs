// What the one-shot label's reading takes and refuses.

use super::{clauses, mask_spans};

// 495 T81: a label is its date with `method: <how>`, either way round; the bare word, an empty how or a quoted label is none.
// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_one_shot_label_is_its_date_and_how_together() {
    for said in [
        "5 s (observed 2026-12-01, method: a stopwatch)",
        "5 s (Observed 2026-12-01; Method: a stopwatch)",
        "5 s, observed 2026-12-01 (method: `time x. y`)",
        "5 s, observed 2026-12-01 method: x",
        "5 s (observed 2026-12-01 by v1.2's run,\n  method: the log)",
        "- method: a stopwatch, observed 2026-12-01, 5 s",
    ] {
        let masked = mask_spans(said);
        assert!(clauses(&masked).iter().all(|(_, l)| *l), "{said}");
    }
    for said in [
        "observed 2026-12-01, the new method took 5 min",
        "observed 2026-12-01, the new method: took 5 min",
        "the new method: took 5 min, observed 2026-12-01",
        "5 s (observed 2026-12-01, method: )",
        "5 s (observed 2026-12-01, by the method above)",
        "5 s, observed 2026-12-01. The method: a stopwatch",
        "- observed 2026-12-01, 5 s\n- method: a stopwatch",
        "5 s, `observed 2026-12-01, method: a stopwatch`",
    ] {
        let masked = mask_spans(said);
        assert!(clauses(&masked).iter().all(|(_, l)| !*l), "{said}");
    }
    let two = clauses("5 s (observed 2026-12-01; method: x); then 9 s");
    assert_eq!(
        two,
        [
            ("5 s (observed 2026-12-01; method: x);", true),
            (" then 9 s", false)
        ]
    );
}
