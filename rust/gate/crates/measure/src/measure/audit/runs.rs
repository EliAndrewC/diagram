// The cohort crate's test runs, by time, from the repository's event logs. They tell the `sync-with-main` `closing-owes` rows that
// tests wrote into the live guard log from a real refusal's, which no field or content does.
//
// Two tests of `rust/gate/crates/cohort` (`push/tests.rs`) once wrote such a row at each run. Each test or coverage run of that
// crate writes a `Phase` line with its span, so a row written inside a span is the run's. The signal is a sharp one: when it was
// measured, 359 of the 361 rows as new as the event logs stood inside a span, and the spans cover 0.25% of that time. A row older
// than the first `Phase` line has no span to stand in, so it cannot be told.

use std::path::{Path, PathBuf};

use karo_gate_core::codeid::common_git_dir;
use serde_json::Value;

// From this moment on no test writes the live guard log, so a later row is a real refusal's wherever it stands. Without the bound,
// one written during a later test run would be left out.
pub(super) const FIXTURES_END: &str = "2026-11-27T06:41:00";

// The event logs' first `Phase` line and the cohort crate's test runs, each `(start, end)` to the whole second.
#[derive(Default)]
pub(super) struct Runs {
    pub(super) first: Option<String>,
    spans: Vec<(String, String)>,
}

// The event-log directory of `base`'s repository, where it has one.
fn events_dir(base: &Path) -> Option<PathBuf> {
    Some(common_git_dir(base)?.join("karo-events")).filter(|d| d.is_dir())
}

// A time to the whole second, as a guard row's `utc` is written (`2026-11-22T10:00:00Z`): its first 19 characters.
fn second(t: &str) -> &str {
    t.get(..19).unwrap_or(t)
}

impl Runs {
    // Read from the event logs of `cwd`'s repository, which every tree of the checkout shares.
    pub(super) fn read(cwd: &Path) -> Self {
        let mut runs = Self::default();
        if let Some(dir) = events_dir(cwd) {
            for name in super::super::events::names(&dir) {
                if Path::new(&name).extension().is_some_and(|x| x == "jsonl") {
                    runs.add(&std::fs::read_to_string(dir.join(name)).unwrap_or_default());
                }
            }
        }
        runs
    }

    // The `Phase` lines of one log's text: every one moves `first`; a cohort crate's test or coverage run is a span.
    fn add(&mut self, text: &str) {
        for line in text.lines().filter(|l| l.contains("\"Phase\"")) {
            let Ok(e) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let at = |k: &str| e.get(k).and_then(Value::as_str).map(second);
            let (Some(t0), Some(t1)) = (at("t0"), at("t1")) else {
                continue;
            };
            if self.first.as_deref().is_none_or(|f| t0 < f) {
                self.first = Some(t0.to_owned());
            }
            let cohort = e.get("crates").and_then(Value::as_array).is_some_and(|cs| {
                cs.iter()
                    .any(|c| c.as_str().is_some_and(|c| c.ends_with("crates/cohort")))
            });
            let step = e.get("step").and_then(Value::as_str);
            if cohort && matches!(step, Some("test" | "cover-run")) {
                self.spans.push((t0.to_owned(), t1.to_owned()));
            }
        }
    }

    // Whether a row written at `utc` stands inside a cohort crate's test run.
    pub(super) fn holds(&self, utc: &str) -> bool {
        let at = second(utc);
        self.spans
            .iter()
            .any(|(a, b)| a.as_str() <= at && at <= b.as_str())
    }
}
