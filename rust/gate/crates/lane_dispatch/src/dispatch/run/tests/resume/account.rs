// The resume of a builder that `make builders-start ACCOUNT=` started.

use serde_json::json;

use super::super::moves_named;
use super::{dispatch_with, held, swept, woke};
use crate::dispatch::run::DISPATCHED;

// Catches a builder started on an account of its own whose resume goes to the setting's: here the login, which starts it.
// Asserts BUILDER_ACCOUNT_BY_KNOB.named_start_own_account.
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
#[test]
fn a_resume_stays_on_the_account_its_first_start_was_given() {
    let h = held("s2203-resume", "477 T16; NOT met: its context cap");
    dispatch_with(
        &h,
        "/a/2.log",
        "2026-12-14T08:02:00Z",
        &json!({"account": "eli"}),
    );
    let _ = swept(&h);
    let said = moves_named(&h.common, "run-ended").to_vec();
    let all = serde_json::to_string(&(said, woke(&h.common))).unwrap();
    assert!(all.contains("builder-account is eli"), "{all}");
    let made = moves_named(&h.common, DISPATCHED);
    assert!(made.iter().all(|m| m["resumes"] != "/a/2.log"), "{made:?}");
}
