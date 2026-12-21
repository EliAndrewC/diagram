// The records `make tool-yield` counts (feature 406 T04; feature 449 T120, from `tool_yield.py`): the guard log, every clone's usage
// and event logs, the review ledger, the round arbiter's rulings and the bypass log, each read as the Python read it - a line that is
// not JSON skipped, a file that cannot be read skipped where the Python skipped it, and a bypass record that is no object the
// Python's raise. The guard log and the clones are walked in the directory's own order, as `pathlib`'s and `glob`'s walks are: a time
// `utc` cannot read is 0, which restarts a tool's first use (`Tally::use_at`), so the order is the Python's.
//
// EACH RECORD IS TALLIED AS IT IS READ AND KEPT NO LONGER (497 T18): the guard log, the usage log and the event logs were read
// into whole vectors of rows first, which on 2026-12-19 stood at 2.8 GB over 628 MB of event logs when the laptop's memory watch
// killed the run; a re-run on 2026-12-21 passed 4.76 GB resident in 44.8 s and was stopped at a 5 GB cap.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::BufRead as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::py_text::{split, strip};
use l7r_gate_core::measure::tool_inventory::{ending, read_text};
use l7r_records::features::splitlines;
use serde_json::{Map, Value};

use super::super::events::{or_s, py_str, re, truthy, ts, Raised};
use super::{entry, guard_kind, Tools, DAY};

type Row = Map<String, Value>;

// The guards' interventions and likely misfires by the event a firing logged.
const GUARD_HIT: [&str; 6] = [
    "blocked",
    "refused",
    "rewrote",
    "reminded",
    "warned",
    "blocked-cadence",
];
const GUARD_MISS: [&str; 1] = ["escaped"];

// A pass with a finding: a verdict word, a bare "findings" (not "0 findings"), or a count above 0 of a finding kind (measured
// 2026-10-19 on the ledger: "findings" is the commonest verdict; "TRUTH 1", "1 FIX, 1 NOTE", "1 VOCABULARY" its counted forms).
static FINDING: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?i)BLOCK|CHANGES|DRIFT|MISLABEL|NEEDS|TOUCHES|change-route|process-fault|FAIL|CONTRADICT|NOT-FOUND|DIFFERS",
        r"|(?<![0-9] )\bfindings\b|\b[1-9]\d* (?:FIX|VOCABULARY|HISTORY|SESSION|DRIFTED|MISLABELED|findings?|unfootnoted)",
        r"|\b(?:TRUTH|COVERAGE|LINKS) [1-9]",
    ))
});
static DATE: LazyLock<Regex> = LazyLock::new(|| re(r"^\d{4}-\d\d-\d\d"));

// Seconds since the epoch of an ISO time (`...Z` or with an offset); 0 where it is unreadable (`utc`).
#[must_use]
pub fn utc(text: &str) -> f64 {
    ts(text).unwrap_or(0.0)
}

// Each JSON object of a JSONL file handed to `fold` as its line is read, none kept here (497 T18): a line decoded with
// `errors="replace"` and split at every line break `splitlines` knows, one that is not a JSON object skipped; none where `path`
// is no file. The step-back's readers read through it too.
//
// # Errors
//
// The file cannot be read (the Python's `OSError`), or `fold`'s own error, which ends the read.
pub fn each_object(
    path: &Path,
    mut fold: impl FnMut(Row) -> Result<(), Raised>,
) -> Result<(), Raised> {
    read_objects(path, &mut fold)
}

// `each_object`'s read, compiled once rather than once a fold, so its error path is one code every caller shares (a generic
// copy no caller's file fails to read was a line no test reached, lane-633).
fn read_objects(
    path: &Path,
    fold: &mut dyn FnMut(Row) -> Result<(), Raised>,
) -> Result<(), Raised> {
    if !path.is_file() {
        return Ok(());
    }
    let os = |e: std::io::Error| format!("OSError: {}: {e}", path.display());
    let mut reader = std::io::BufReader::new(std::fs::File::open(path).map_err(os)?);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).map_err(os)? == 0 {
            return Ok(());
        }
        for l in splitlines(&String::from_utf8_lossy(&line)) {
            if let Ok(Value::Object(m)) = serde_json::from_str(l) {
                fold(m)?;
            }
        }
    }
}

// A JSONL file's objects, none where it cannot be read (`jsonl`): for the small logs (the arbiter's rulings) alone.
#[must_use]
pub fn jsonl(path: &Path) -> Vec<Row> {
    let mut out = Vec::new();
    each_object(path, |m| {
        out.push(m);
        Ok(())
    })
    .unwrap_or_default();
    out
}

// Every guard-log firing tallied as its file is read, in the directory's order (`guard_rows`), then every one the host's nightly tidy
// packed into the log's `archive/` (483 T66: the directory holds only today's), an archived entry still in the directory read there.
pub fn tally_guards(t: &mut Tools, guard_log: &Path) {
    let mut live = HashSet::new();
    for p in ending(guard_log, ".json") {
        live.extend(p.file_name().map(|n| n.to_string_lossy().into_owned()));
        let Ok(bytes) = std::fs::read(&p) else {
            continue;
        };
        tally_bytes(t, &bytes);
    }
    crate::measure::guard_log::each_archived(
        guard_log,
        |_| true,
        &live,
        |_, bytes| {
            tally_bytes(t, bytes);
        },
    );
}

// One guard-log entry's bytes tallied where they are a JSON object.
fn tally_bytes(t: &mut Tools, bytes: &[u8]) {
    if let Ok(Value::Object(row)) = serde_json::from_str(&String::from_utf8_lossy(bytes)) {
        tally_guard(t, &row);
    }
}

// The main checkout's git directory, where the event and usage logs live (`git_dirs`): the layout resolver's main checkout (463
// T056), whose `.git` every `.worktrees/<role>` names through its `.git` FILE. A directory is listed only where it owns its git
// directory, as the Python's `.git` directory test kept it: a worktree, whose git directory is the checkout's, never. The session
// clones under `<checkout>/.clones/`, read beside it until 476 T41, stand no more in the new shape (476 T79's reading).
#[must_use]
pub fn git_dirs(root: &Path) -> Vec<PathBuf> {
    let base = l7r_base::layout::Layout::of(root)
        .map_or_else(|| root.to_path_buf(), |l| l.main_checkout());
    own_git_dir(&base).into_iter().collect()
}

// The git directory `dir` owns - the resolver's common directory where `dir` is its owner - else None: a worktree (its `.git` a
// file naming another's) and a directory in no repository of its own (one above it resolved) have none.
fn own_git_dir(dir: &Path) -> Option<PathBuf> {
    let owner = std::fs::canonicalize(dir).ok()?;
    l7r_base::layout::common_dir(dir).filter(|c| c.parent() == Some(owner.as_path()))
}

// (date, check, verdict, class and missed cells, acted on) of the ledger's measured table.
//
// # Errors
//
// The ledger is not UTF-8 or cannot be read.
pub fn ledger_rows(root: &Path) -> Result<Vec<[String; 5]>, Raised> {
    // the folder's month files joined, each read as the one file was (484 T04)
    let mut text = String::new();
    for f in l7r_records::ledger::folder::files(&root.join(l7r_records::ledger::folder::DIR)) {
        text.push_str(&read_text(&f)?);
        text.push('\n');
    }
    let Some(start) = text.find("| date | check | subject | verdict |") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for line in splitlines(&text[start..]).into_iter().skip(2) {
        let cells: Vec<&str> = strip(line)
            .trim_matches('|')
            .split('|')
            .map(strip)
            .collect();
        if cells.len() >= 8 && DATE.is_match(cells[0]).unwrap_or(false) {
            out.push([
                cells[0].to_owned(),
                cells[1].to_owned(),
                cells[3].to_owned(),
                format!("{} {}", cells[5], cells[6]),
                cells[7].to_owned(),
            ]);
        }
    }
    Ok(out)
}

fn tally_guard(t: &mut Tools, row: &Row) {
    let g = py_or(row.get("guard"), "?");
    let when = utc(&or_s(row, "utc"));
    let event = or_s(row, "event");
    let tool = entry(t, "guard", &g);
    tool.use_at(when);
    tool.hit(when, GUARD_HIT.contains(&event.as_str()));
    tool.miss(when, GUARD_MISS.contains(&event.as_str()));
}

// `str(value or default)`.
fn py_or(value: Option<&Value>, default: &str) -> String {
    value
        .filter(|v| truthy(v))
        .map_or_else(|| default.to_owned(), py_str)
}

fn is(row: &Row, key: &str, text: &str) -> bool {
    row.get(key).and_then(Value::as_str) == Some(text)
}

// The usage logs' runs, each tallied as its line is read; returns when the log began (the target counts before it come from the
// event logs).
pub fn tally_usage(t: &mut Tools, logs: &[PathBuf]) -> f64 {
    let mut began = 0.0f64;
    for p in logs {
        each_object(p, |row| {
            began = usage_row(t, &row, began);
            Ok(())
        })
        .unwrap_or_default();
    }
    began
}

// One usage-log run tallied; returns when the log began, `began` the earliest before it.
fn usage_row(t: &mut Tools, row: &Row, began: f64) -> f64 {
    let when = utc(&or_s(row, "utc"));
    let kind = py_or(row.get("kind"), "step");
    let name = row.get("tool").map_or_else(|| "None".to_owned(), py_str);
    let tool = entry(t, guard_kind(&kind), &name);
    tool.use_at(when);
    tool.hit(
        when,
        ["refused", "changed", "failed"]
            .iter()
            .any(|o| is(row, "outcome", o)),
    );
    if began == 0.0 {
        when
    } else {
        began.min(when)
    }
}

// Targets: runs before the usage log began, and every session run's outcome; reviews: dispatches. Each event is tallied as its
// line is read; only the make runs' ids are kept to the end, where their outcomes are settled.
pub fn tally_events(t: &mut Tools, logs: &[PathBuf], usage_began: f64) {
    let mut runs = Runs::default();
    for p in logs {
        each_object(p, |row| {
            runs.event(t, &row);
            Ok(())
        })
        .unwrap_or_default();
    }
    runs.settle(t, usage_began);
}

// The sessions' make runs: each PreToolUse's (id, (target, time)) and the ids that ended, or failed.
#[derive(Default)]
struct Runs {
    // `pre` is a dict: a repeated id keeps its first place and takes the later value
    pre: Vec<(String, (String, f64))>,
    at: HashMap<String, usize>,
    post: HashSet<String>,
    failed: HashSet<String>,
}

impl Runs {
    fn event(&mut self, t: &mut Tools, row: &Row) {
        // a line no hook wrote (feature 451 T05: a gate tool's `Phase` names its run's make target) is passed over before its time
        if super::super::events::ASIDE.contains(&or_s(row, "ev").as_str()) {
            return;
        }
        let when = utc(&or_s(row, "t"));
        let id = || row.get("id").map_or_else(|| "None".to_owned(), py_str);
        if row.get("make").is_some_and(truthy) {
            if is(row, "ev", "PreToolUse") {
                let value = (py_str(&row["make"]), when);
                if let Some(i) = self.at.get(&id()) {
                    self.pre[*i].1 = value;
                } else {
                    self.at.insert(id(), self.pre.len());
                    self.pre.push((id(), value));
                }
            } else if is(row, "ev", "PostToolUse") {
                self.post.insert(id());
            } else if is(row, "ev", "PostToolUseFailure") {
                self.failed.insert(id());
            }
        } else if is(row, "ev", "SubagentStart") && row.get("agent").is_some_and(truthy) {
            entry(t, "review", &py_str(&row["agent"])).use_at(when);
        }
    }

    fn settle(self, t: &mut Tools, usage_began: f64) {
        for (tid, (name, when)) in &self.pre {
            let tool = entry(t, "target", name);
            if usage_began == 0.0 || *when < usage_began {
                tool.use_at(*when);
            }
            if self.failed.contains(tid) || !self.post.contains(tid) {
                tool.hit(*when, true);
            }
        }
        if usage_began != 0.0 {
            // a run the usage log counts that no session's event matches has no outcome record
            let mut seen: HashMap<&str, usize> = HashMap::new();
            for (_, (name, when)) in &self.pre {
                if *when >= usage_began {
                    *seen.entry(name.as_str()).or_default() += 1;
                }
            }
            for ((kind, name), tool) in t.iter_mut() {
                if kind == "target" {
                    let after = tool.uses.iter().filter(|u| **u >= usage_began).count();
                    tool.unseen =
                        after.saturating_sub(seen.get(name.as_str()).copied().unwrap_or(0));
                }
            }
        }
    }
}

// Reviews' findings and misfires; returns the checks the ledger holds rows for.
pub fn tally_ledger(t: &mut Tools, rows: &[[String; 5]]) -> BTreeSet<String> {
    let mut held = BTreeSet::new();
    for [date, check, verdict, missed, acted] in rows {
        let tool = entry(t, "review", check);
        held.insert(check.clone());
        let when = utc(&format!("{date}T00:00:00Z"));
        if !tool.uses.is_empty() && when < tool.first - DAY {
            continue; // before its dispatches are recorded: findings and uses cover the same span
        }
        if tool.uses.is_empty() {
            tool.first = if tool.first == 0.0 {
                when
            } else {
                tool.first.min(when)
            };
        }
        tool.hit(when, FINDING.is_match(verdict).unwrap_or(false));
        tool.miss(
            when,
            acted.to_lowercase().contains("declined") || missed.contains("MISSED-BY-REVIEWER"),
        );
    }
    held
}

// The round arbiter's outcomes, from every feature's `arbiter.jsonl` (it keeps no ledger rows): a ruling that changed the route,
// found a process fault or named a tooling fix is its intervention. Returns whether any ruling was read.
pub fn tally_arbiter(t: &mut Tools, root: &Path) -> bool {
    let tool = entry(t, "review", "round-arbiter");
    let mut read = false;
    // every feature, in either layout (498 T04)
    for d in l7r_records::features::feature_dirs(&root.join("specs")) {
        for row in jsonl(&d.join("arbiter.jsonl")) {
            if !row.get("ruling").is_some_and(truthy) {
                continue;
            }
            read = true;
            let when = utc(&or_s(&row, "utc"));
            if !tool.uses.is_empty() && when < tool.first - DAY {
                continue;
            }
            let changed = is(&row, "ruling", "change-route") || is(&row, "ruling", "process-fault");
            tool.hit(when, changed || row.get("tooling_fix").is_some_and(truthy));
        }
    }
    read
}

// A target's rule escaped through its bypass route (the bypass log), counted only from when its use record begins.
//
// # Errors
//
// A bypass record that is no object: the Python's `AttributeError`.
pub fn tally_bypass(t: &mut Tools, root: &Path) -> Result<(), Raised> {
    for e in std::fs::read_dir(l7r_records::records::log_dir(
        root,
        l7r_records::records::BYPASS,
    ))
    .into_iter()
    .flatten()
    .flatten()
    {
        for p in ending(&e.path(), ".json") {
            let Ok(text) = read_text(&p) else {
                continue;
            };
            let row = match serde_json::from_str(&text) {
                Ok(Value::Object(m)) => m,
                Ok(_) => return Err("AttributeError: a bypass record that is no object".to_owned()),
                Err(_) => continue,
            };
            let target = or_s(&row, "target");
            let Some(name) = split(&target).first().map(|s| (*s).to_owned()) else {
                continue;
            };
            let when = utc(&or_s(&row, "utc"));
            if let Some(tool) = t.get_mut(&("target".to_owned(), name)) {
                if tool.first != 0.0 && when >= tool.first {
                    tool.miss(when, true);
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
