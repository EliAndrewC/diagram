// A tier's repair given back by its light builder, which can compile nothing, started again in a Rust tree with no session woken.

use std::path::Path;

use karo_lane::lane_wake::agent::{LOG, MOVED, PID};
use serde_json::Value;

use super::{last_owed, owe_in, stranded, AGENT, BRIEF};
use crate::dispatch::builder::{self, FIELD};
use crate::dispatch::run;

// Starts again, in a Rust tree, the builder of each [`super::stranded`] repair that a light builder gave back (`run::steps::given_back`), on its
// `owed` line as it stood and under its repair's turn ([`builder::claimed`]). A start that is refused writes that line as any other's
// ([`super::owe`]), the session's to act on. Returns the `owed` lines written.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
#[must_use]
pub fn to_rust(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    let mut made = Vec::new();
    for l in stranded(common, proc) {
        let Some(turn) = builder::claimed(common, &l, &|| stranded(common, proc)) else {
            continue;
        };
        if !run::steps::given_back(common, env, now, &l) {
            continue;
        }
        let mut m = l.as_object().cloned().unwrap_or_default();
        for k in ["utc", "event", MOVED, PID, LOG, FIELD, BRIEF, AGENT] {
            m.remove(k);
        }
        if owe_in(common, env, &Value::Object(m), Some(&turn)).is_ok() {
            made.extend(
                last_owed(common)
                    .into_iter()
                    .filter(|x| x["repair"] == l["repair"]),
            );
        }
    }
    made
}

#[cfg(test)]
mod tests;
