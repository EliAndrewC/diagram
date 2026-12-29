// `make audit`'s guard firings, less the rows that tests wrote into the live guard log.
//
// Tests of three crates once wrote rows into `~/.claude/guard-log`, and those rows remain. Counted, they would lower the plan
// gate's escape rate from 69% to 48%. No field marks one: its session is `unknown` and its `cwd` and `transcript` are empty, as in
// every row a gate tool writes outside a hook. So a row is told by its content:
//
// - a `checks` `check-closed` row whose reason is the tests' own "nothing to close here";
// - a `plan-gate` or `task-add` row that names a feature with no `specs/` directory.
//
// A real firing could match either: a session closing checks with those very words, or a feature the reading tree does not have
// yet. So the line that says what was left out names each feature with its count, and a tree with no `specs/` directory at all
// leaves out none of the second kind.
//
// The `sync-with-main` `closing-owes` rows that tests wrote are byte for byte a real refusal's, so a signal from outside the row
// tells them: the times of the cohort crate's test runs (`runs.rs`). A row inside such a run is left out. A row older than the
// event logs cannot be told: it stays counted, and makes the guard's escape rate unknown. Any other row, and any row after
// `FIXTURES_END`, is a real refusal's. Beside the unknown rate the guard's line gives a rate over its told rows, those that are
// kept and are as new as the event logs, once there are `TOLD_ENOUGH` of them; until then it says how many are missing.

use std::path::Path;

use serde_json::Value;

use super::runs::{Runs, FIXTURES_END};

// The detail the tests close their checks with.
const CLOSED: &str = "nothing to close here";

// What the left-out rows were, for the line that says so.
#[derive(Default)]
pub(super) struct LeftOut {
    closed: usize,
    plan: Vec<(String, usize)>,
    task: Vec<(String, usize)>,
    // The cohort crate's test runs, the signal for the `closing-owes` rows.
    runs: Runs,
    // `closing-owes` rows inside one of those runs, left out.
    in_run: usize,
    // `closing-owes` rows before the event logs' first `Phase` line, counted, which no signal tells apart.
    untold: usize,
    // The guard's kept rows at or after that line, `(blocked, escaped)`: the rows a signal can tell.
    told: (usize, usize),
}

// The told rows a rate is given over. GUESS: below 20 one row moves the rate by five points or more, so it would read as a
// measurement it is not; a knob to move.
// PROCESS: GUARD_FIRINGS_LOGGED.told_rate
pub(super) const TOLD_ENOUGH: usize = 20;

// The guard whose `closing-owes` rows only a signal from outside the row tells apart.
pub(super) const SYNC: &str = "sync-with-main";

// `<digits>-<slug>`, a feature directory's name.
fn feature_like(name: &str) -> bool {
    let Some((number, slug)) = name.split_once('-') else {
        return false;
    };
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// The feature a gate row names where it writes one: the plan gate's `<feature>: ...` or `specs/open/features/<feature>`, the task-add's
// `<feature> T<n>: ...`.
fn named(guard: &str, detail: &str) -> Option<String> {
    let name = match guard {
        // its directory's path, in either layout of `specs/`
        "plan-gate" => karo_records::features::lookup::read(detail)
            .filter(|r| r.file.is_empty() && !detail.contains(' '))
            .map(|r| r.unit.name())
            .or_else(|| detail.split_once(": ").map(|(head, _)| head))?,
        "task-add" => detail.split_once(' ').map(|(head, _)| head)?,
        _ => return None,
    };
    feature_like(name).then(|| name.to_owned())
}

fn tally(slugs: &mut Vec<(String, usize)>, slug: String) {
    if let Some(at) = slugs.iter().position(|(s, _)| *s == slug) {
        slugs[at].1 += 1;
    } else {
        slugs.push((slug, 1));
    }
}

impl LeftOut {
    // Nothing left out yet; `runs` the cohort crate's test runs the event logs hold.
    pub(super) fn new(runs: Runs) -> Self {
        Self {
            runs,
            ..Self::default()
        }
    }

    // Whether `guard`'s escape rate rests on rows no signal tells apart.
    pub(super) fn untold(&self, guard: &str) -> bool {
        guard == SYNC && self.untold > 0
    }

    // Whether a `closing-owes` row written at `utc` is a fixture's (a cohort test run holds it), tallying one no signal tells.
    fn closing(&mut self, utc: &str) -> bool {
        if utc >= FIXTURES_END {
            return false;
        }
        if self.runs.holds(utc) {
            self.in_run += 1;
            return true;
        }
        if self.runs.first.as_deref().is_none_or(|f| utc < f) {
            self.untold += 1;
        }
        false
    }

    // PROCESS: GUARD_FIRINGS_LOGGED.told_rate
    // What the told rows say beside the guard's unknown rate: a rate over them, or how many it is short.
    pub(super) fn told_rate(&self) -> String {
        let (blocked, escaped) = self.told;
        let n = blocked + escaped;
        if n < TOLD_ENOUGH {
            return format!(
                "; since the event logs began {n} told, {} short of a rate",
                TOLD_ENOUGH - n
            );
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a rate of two counts, as the guard's own"
        )]
        let r = escaped as f64 / n as f64;
        format!("; since the event logs began {:.0}% ({n} told)", r * 100.0)
    }

    // PROCESS: GUARD_FIRINGS_LOGGED.fixtures_left_out
    // Whether `row` is a fixture's (and so tallied here), a kept row of the one guard tallied as told where a signal can tell it;
    // `specs` the reading tree's `specs/` directory.
    pub(super) fn take(&mut self, row: &Value, specs: &Path) -> bool {
        let text = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or_default();
        let fixture = self.fixture(row, specs);
        if !fixture && text("guard") == SYNC {
            let since = self.runs.first.as_deref().is_some_and(|f| text("utc") >= f);
            match text("event") {
                "blocked" if since => self.told.0 += 1,
                "escaped" if since => self.told.1 += 1,
                _ => {}
            }
        }
        fixture
    }

    // Whether `row` is a fixture's, tallied by its class.
    fn fixture(&mut self, row: &Value, specs: &Path) -> bool {
        let text = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or_default();
        let (guard, detail) = (text("guard"), text("detail"));
        if guard == "checks" && text("rule") == "check-closed" && detail == CLOSED {
            self.closed += 1;
            return true;
        }
        if guard == SYNC && text("rule") == "closing-owes" {
            return self.closing(text("utc"));
        }
        let Some(slug) = named(guard, detail) else {
            return false;
        };
        let root = specs.parent().unwrap_or(specs);
        if !specs.is_dir() || karo_records::features::lookup::dir_named(root, &slug).is_some() {
            return false;
        }
        tally(
            if guard == "plan-gate" {
                &mut self.plan
            } else {
                &mut self.task
            },
            slug,
        );
        true
    }

    // The lines that say what was left out, none where nothing was.
    pub(super) fn lines(&self) -> Vec<String> {
        let sum = |slugs: &[(String, usize)]| slugs.iter().map(|(_, n)| n).sum::<usize>();
        let total = self.closed + sum(&self.plan) + sum(&self.task) + self.in_run;
        let mut out = Vec::new();
        let mut parts = Vec::new();
        if self.closed > 0 {
            parts.push(format!("checks check-closed \"{CLOSED}\" {}", self.closed));
        }
        for (guard, slugs) in [("plan-gate", &self.plan), ("task-add", &self.task)] {
            if slugs.is_empty() {
                continue;
            }
            let mut by = slugs.clone();
            by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let each: Vec<String> = by.iter().map(|(s, n)| format!("{s} {n}")).collect();
            parts.push(format!(
                "{guard} naming a feature with no specs/ directory {} ({})",
                sum(slugs),
                each.join(", ")
            ));
        }
        if self.in_run > 0 {
            parts.push(format!(
                "{SYNC} closing-owes inside a cohort crate's test run {}",
                self.in_run
            ));
        }
        if total > 0 {
            out.push(format!(
                "  left out, as test fixtures' rows (451 T444, T468): {total} - {}",
                parts.join("; ")
            ));
        }
        if self.untold > 0 {
            out.push(format!(
                "  cannot tell (451 T468): {SYNC} closing-owes {} {} - a fixture's row is a real refusal's byte for byte, so its escape rate is unknown",
                self.untold,
                self.runs.first.as_ref().map_or_else(
                    || "with no event log's Phase line to read".to_owned(),
                    |f| format!("before the event logs' first Phase line, {f}Z, with no test run to stand in")
                )
            ));
        }
        out
    }
}
