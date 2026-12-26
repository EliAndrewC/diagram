// The run's kept tests on real `git` and `make`, at most five (491 plan D4, `KEPT_E2E`), here so that the filter `e2e::` names them. Each
// file's header says why no description held in memory stands in for its test. A sixth is folded into one of these, or its decision is
// tested on values beside the code.

use super::*;

// The lane's log lines of `event`, in order.
fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

mod fixup;
mod layout;
mod placed;
mod review;
mod stream;
