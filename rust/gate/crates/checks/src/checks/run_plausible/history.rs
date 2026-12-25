// The floor against the runs on record (`tree_scans.rs`): it refuses the two dry runs that once recorded themselves green, and no run on
// record is as fast beside its day's median but those two. A baseline moved so far that the floor no longer tells them apart is named here.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use super::{check, floor_for};

// The two green runs of `make done` that were dry runs, by their start.
const DRY_RUNS: [&str; 2] = ["2026-09-05T18:01:45", "2026-09-05T18:07:40"];
// Fewer green full runs than this, and the store is not the record.
// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
const RUNS_LEAST: usize = 100;
// A run under this share of its day's median is implausible.
// PROCESS: PUSH_NEEDS_GREEN_GATE.floor_tried_on_record
const SHARE: f64 = 0.02;

// Every JSON file at any depth under `dir`.
fn rows_under(dir: &Path, out: &mut Vec<Value>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rows_under(&path, out);
        } else if let Ok(row) =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default())
        {
            out.push(row);
        }
    }
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    if n % 2 == 1 {
        values[n / 2]
    } else {
        values[n / 2 - 1].midpoint(values[n / 2])
    }
}

// A run's start, to the second, and its seconds, where it is a green full run of `make done`. An incremental run is left out: `check` holds
// it to the absolute floor alone, since a gate whose every check reuses its kept result runs in seconds, and is no dry run.
fn full_run(row: &Value) -> Option<(&str, f64)> {
    let full = row["target"] == "done" && row["result"] == "green" && row["mode"] != "incremental";
    let start = row["utc"].as_str()?.get(..19)?;
    full.then(|| (start, row["seconds"].as_f64().unwrap_or(0.0)))
}

// What the runs on record say against the floor of the tree at `root`.
fn problems(rows: &[Value], root: &Path) -> Vec<String> {
    let runs: Vec<(&str, f64)> = rows.iter().filter_map(full_run).collect();
    let mut bad = Vec::new();
    if runs.len() <= RUNS_LEAST {
        bad.push(format!("only {} green full gate runs in the run records' store - fill it with make records-move or make state-restore", runs.len()));
    }
    let mut days: HashMap<&str, Vec<f64>> = HashMap::new();
    for (start, seconds) in &runs {
        days.entry(&start[..10]).or_default().push(*seconds);
    }
    let medians: HashMap<&str, f64> = days
        .into_iter()
        .map(|(day, mut seconds)| (day, median(&mut seconds)))
        .collect();
    let mut fast: Vec<(&str, f64)> = runs;
    fast.retain(|(start, seconds)| *seconds < SHARE * medians[&start[..10]]);
    fast.sort_by_key(|r| r.0);
    let starts: Vec<&str> = fast.iter().map(|r| r.0).collect();
    if starts != DRY_RUNS {
        bad.push(format!("the green runs far under their day's median are {starts:?}, and the dry runs known are {DRY_RUNS:?} - look at each new one: a dry run is a hole in the floor (rust/gate/crates/checks/src/checks/run_plausible.rs), a true run joins the known"));
    }
    for (start, seconds) in fast {
        if check(root, "done", seconds, "", "full").is_none() {
            bad.push(format!("the floor lets the {seconds:.0} s run of {start} record itself green - the baseline of `done` in the ratchet table is too low to tell a dry run"));
        }
    }
    for target in ["done", "quick"] {
        if floor_for(root, target).is_none() {
            bad.push(format!("the ratchet table pins no baseline for `{target}`, so no run of it is too fast - pin one again"));
        }
    }
    bad
}

pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let mut rows = Vec::new();
    // the clone's store of run records (`make state-restore` brings it to a fresh clone)
    let store = l7r_records::records::log_dir(root, l7r_records::records::RUN);
    rows_under(&store, &mut rows);
    problems(&rows, root)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn run(utc: &str, seconds: f64) -> Value {
        json!({"target": "done", "result": "green", "utc": format!("{utc}Z"), "seconds": seconds})
    }

    // A record of 101 true runs over two days, one of an even count, and the two dry runs.
    fn record() -> Vec<Value> {
        let mut rows: Vec<Value> = (0..50)
            .map(|n| run(&format!("2026-09-05T10:00:{n:02}"), 400.0))
            .collect();
        rows.extend((0..51).map(|n| run(&format!("2026-09-06T10:00:{n:02}"), 400.0)));
        rows.extend(DRY_RUNS.map(|d| run(d, 4.0)));
        rows
    }

    fn tree(baseline: u32) -> l7r_base::tempdir::TempDir {
        let dir = crate::checks::scratch("plausible-history");
        let table =
            format!("{{\"quick\": {{\"baseline\": 11}}, \"done\": {{\"baseline\": {baseline}}}}}");
        crate::checks::tests::put(&dir, "docs/settings/ratchets.json", &table);
        dir
    }

    // Would catch a floor that no longer refuses the known dry runs, a new run as fast as they were, and a store with no record in it.
    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    // Asserts PUSH_NEEDS_GREEN_GATE.floor_tried_on_record.
    #[test]
    fn the_known_dry_runs_are_refused_and_a_new_one_or_a_low_floor_is_named() {
        let dir = tree(400);
        assert_eq!(problems(&record(), &dir), Vec::<String>::new());
        let mut more = record();
        more.push(run("2026-09-06T11:00:00", 3.0));
        // an incremental run may be as fast
        more.push(json!({"target": "done", "result": "green", "mode": "incremental", "utc": "2026-09-06T12:00:00Z", "seconds": 3}));
        let said = problems(&more, &dir);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("\"2026-09-06T11:00:00\"], and the dry runs known"));
        let low = problems(
            &[
                run("2026-09-05T10:00:00", 9000.0),
                run(DRY_RUNS[0], 90.0),
                run(DRY_RUNS[1], 90.0),
                run("2026-09-05T10:00:01", 9000.0),
                run("2026-09-05T10:00:02", 9000.0),
            ],
            &dir,
        )
        .join("\n");
        assert!(low.contains("only 5 green full gate runs"), "{low}");
        let lets = low.contains("the floor lets the 90 s run of 2026-09-05T18:01:45");
        assert!(lets, "{low}");
        assert!(
            problems(&record(), &crate::checks::scratch("plausible-no-table"))
                .join("\n")
                .contains("no baseline for `quick`")
        );
    }

    #[test]
    fn the_records_are_read_at_every_depth_of_the_store() {
        let dir = tree(400);
        crate::checks::tests::put(&dir, "log/2026/a.json", "{\"n\": 1}");
        crate::checks::tests::put(&dir, "log/b.json", "{\"n\": 2}");
        crate::checks::tests::put(&dir, "log/c.json", "torn");
        let mut rows = Vec::new();
        rows_under(&dir.join("log"), &mut rows);
        assert_eq!(rows.len(), 2);
    }
}
