// The turns and output tokens of every task the usage log holds, for a report that sets them beside its own figures.
//
// A TASK'S WHOLE is read as the log's own report reads it ([`super::report`]): its last line without `after`, plus the `after` lines
// that follow it.
// PROCESS: TASK_USAGE_LOGGED.reported_from_log_alone

use std::collections::HashMap;
use std::path::Path;

use super::log;

// By task, as the pool's log spells one (`<feature> <tasks by commas>`): its turns and its output tokens. A line that says neither, one
// waiting for its transcripts, leaves its task out.
#[must_use]
pub fn of(common: &Path) -> HashMap<String, (i64, i64)> {
    let mut lines: HashMap<String, Vec<(String, bool, Option<(i64, i64)>)>> = HashMap::new();
    for row in log(common) {
        let Some((feature, tasks)) = super::after::key_of(&row) else {
            continue;
        };
        let text = |k: &str| row.get(k).and_then(|v| v.as_str()).unwrap_or_default();
        let after = row.contains_key("after");
        let at = text(if after { "after" } else { "utc" }).to_owned();
        let turns = row.get("turns").and_then(serde_json::Value::as_i64);
        let output = row.get("tokens").and_then(|t| t["output"].as_i64());
        let of = lines.entry(format!("{feature} {tasks}")).or_default();
        of.push((at, after, turns.zip(output)));
    }
    let whole = |rows: Vec<(String, bool, Option<(i64, i64)>)>| {
        // of two at one moment the later written stands
        let own = rows.iter().filter(|r| !r.1).max_by_key(|r| &r.0)?;
        let later = rows
            .iter()
            .filter(|r| r.1 && r.0 >= own.0)
            .filter_map(|r| r.2);
        Some(later.fold(own.2?, |sum, r| (sum.0 + r.0, sum.1 + r.1)))
    };
    let wholes = lines
        .into_iter()
        .filter_map(|(task, rows)| Some((task, whole(rows)?)));
    wholes.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use karo_os::tempdir::TempDir;

    // Catches a task's later line added to an earlier hand-in's, its later work left out, and a line with no figures read as 0.
    // Asserts TASK_USAGE_LOGGED.later_work_its_own_line.
    #[test]
    fn a_task_is_its_last_line_and_the_work_after_it() {
        let dir = TempDir::new("usage-totals");
        let row = |task: &str, times: &str, figures: &str| {
            format!("{{\"feature\":\"standalone\",\"tasks\":[\"{task}\"],{times}{figures}}}\n")
        };
        let did = |turns: i64, output: i64| {
            format!(",\"turns\":{turns},\"tokens\":{{\"output\":{output}}}")
        };
        let text = [
            row("S1", "\"utc\":\"2026-12-29T10:00:00Z\"", &did(5, 50)),
            row(
                "S1",
                "\"utc\":\"2026-12-29T10:10:00Z\",\"after\":\"2026-12-29T10:00:00Z\"",
                &did(1, 1),
            ),
            row("S1", "\"utc\":\"2026-12-29T11:00:00Z\"", &did(9, 90)),
            row(
                "S1",
                "\"utc\":\"2026-12-29T11:10:00Z\",\"after\":\"2026-12-29T11:00:00Z\"",
                &did(2, 20),
            ),
            row("S2", "\"utc\":\"2026-12-29T11:00:00Z\"", ""),
            "{\"utc\":\"2026-12-29T11:00:00Z\",\"percent\":5}\n".to_owned(),
        ];
        let file = dir.join(super::super::FILE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text.concat()).unwrap();
        assert_eq!(
            of(&dir),
            HashMap::from([("standalone S1".to_owned(), (11, 110))])
        );
    }
}
