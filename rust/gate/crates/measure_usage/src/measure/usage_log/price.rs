// What each finished task cost, weighed by price, for `make how-sure` and `make tasks-landed`: its last whole line in the log and the
// `after` lines since, as the report's own ([`super::report`]). A line does not say which of its cache writes were an hour's, so all are
// weighed as 5-minute ones: every task alike, so that two sides compare.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use super::report::weigh;
use super::sources;

// A line's tokens as fresh ones of the base model, by price; none where it holds no work.
fn line(row: &Value) -> Option<f64> {
    let parts = row["parts"].as_array().filter(|p| !p.is_empty())?;
    let one = |p: &Value| {
        let n = |k: &str| p["tokens"][k].as_i64().unwrap_or(0);
        let counts = [
            0,
            n("fresh"),
            n("cache_write"),
            0,
            n("cache_read"),
            n("output"),
        ];
        weigh(p["model"].as_str().unwrap_or_default(), &counts)
    };
    Some(parts.iter().map(one).sum())
}

// The tokens of each task in the log's `lines`, by its holder's name as the pool's log has it (`<feature> <tasks>`).
#[must_use]
pub fn of_tasks(lines: impl Iterator<Item = String>) -> HashMap<String, f64> {
    let mut whole: HashMap<String, (String, f64)> = HashMap::new();
    let mut later: Vec<(String, String, f64)> = Vec::new();
    let rows = lines.filter(|l| l.contains("\"parts\":[") && l.contains("\"tasks\":["));
    for row in rows.filter_map(|l| serde_json::from_str::<Value>(&l).ok()) {
        let Some(cost) = line(&row) else {
            continue;
        };
        let text = |k: &str| row[k].as_str().unwrap_or_default().to_owned();
        let ids = row["tasks"].as_array().into_iter().flatten();
        let ids: Vec<&str> = ids.filter_map(Value::as_str).collect();
        let key = format!("{} {}", text("feature"), ids.join(","));
        if row["after"].is_string() {
            later.push((key, text("after"), cost));
        } else if whole.get(&key).is_none_or(|(at, _)| *at <= text("utc")) {
            // a line filled in stands later in the log, at the second of the one it is for
            whole.insert(key, (text("utc"), cost));
        }
    }
    for (key, after, cost) in later {
        if let Some((_, sum)) = whole.get_mut(&key).filter(|(at, _)| after >= *at) {
            *sum += cost;
        }
    }
    whole.into_iter().map(|(k, (_, cost))| (k, cost)).collect()
}

// The tokens of the session that worked in the tree `tree` from `from` to `to`, its agents' with them, read from its transcripts under
// `projects`: the log of finished tasks has no line of a research session. None where no transcript of it stands.
#[must_use]
pub fn of_session(projects: &Path, tree: &str, span: (f64, f64)) -> Option<f64> {
    // Claude Code names a project's directory so
    let name = tree.replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    let calls = sources::within(&projects.join(name), span);
    let one = |(model, n): &(String, sources::Counts)| {
        let [turns, fresh, short, long, read, output] = *n;
        weigh(model, &[turns, fresh, short + long, 0, read, output])
    };
    (!calls.is_empty()).then(|| calls.iter().map(one).sum())
}

#[cfg(test)]
mod tests {
    use l7r_os::iso::epoch;
    use l7r_os::tempdir::TempDir;

    use super::{of_session, of_tasks};

    // Catches a research session priced with the session after it in the same tree, or without its agents.
    // Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
    #[test]
    fn a_session_costs_what_its_tree_spent_from_its_start_to_its_end() {
        let dir = TempDir::new("price-session");
        let call = |utc: &str, id: &str| {
            format!(
                r#"{{"type":"assistant","timestamp":"{utc}","message":{{"id":"{id}","model":"claude-opus-5-5","usage":{{"input_tokens":100,"cache_creation_input_tokens":40,"cache_creation":{{"ephemeral_1h_input_tokens":40}},"cache_read_input_tokens":200,"output_tokens":10}}}}}}"#
            )
        };
        let own = dir.join("-diagram--worktrees-pages3");
        let agents = own.join("a/subagents");
        std::fs::create_dir_all(&agents).unwrap();
        let both = [
            call("2026-12-25T04:35:00Z", "m1"),
            call("2026-12-25T05:35:00Z", "m2"),
        ];
        std::fs::write(own.join("a.jsonl"), both.join("\n")).unwrap();
        std::fs::write(
            agents.join("agent-b.jsonl"),
            call("2026-12-25T04:36:00Z", "m3"),
        )
        .unwrap();
        let span = (epoch("2026-12-25T04:34:00Z"), epoch("2026-12-25T04:40:00Z"));
        let price = |tree: &str| of_session(&dir, tree, span);
        assert_eq!(price("/diagram/.worktrees/pages3"), Some(420.0));
        assert_eq!(price("/diagram/.worktrees/pages4"), None);
    }

    fn row(utc: &str, task: &str, more: &str, output: i64) -> String {
        format!(
            r#"{{"utc":"{utc}","feature":"standalone","tasks":["{task}"]{more},"parts":[{{"model":"claude-opus-5-5","tokens":{{"fresh":100,"cache_write":40,"cache_read":200,"output":{output}}}}}]}}"#
        )
    }

    // Catches a task made again counted twice, later work left out, and an older line's later work given to the newer.
    // Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
    #[test]
    fn a_task_costs_its_last_whole_line_and_the_work_since_by_price() {
        let lines = [
            row("2026-12-26T01:00:00Z", "S1", "", 1000),
            row(
                "2026-12-26T01:10:00Z",
                "S1",
                r#","after":"2026-12-26T01:00:00Z""#,
                500,
            ),
            row("2026-12-26T02:00:00Z", "S1", "", 10),
            row(
                "2026-12-26T02:10:00Z",
                "S1",
                r#","after":"2026-12-26T02:00:00Z""#,
                20,
            ),
            row("2026-12-26T01:30:00Z", "S1", r#","filled":true"#, 7000),
            row(
                "2026-12-26T03:00:00Z",
                "S2",
                r#","after":"2026-12-26T02:00:00Z""#,
                20,
            ),
            r#"{"utc":"2026-12-26T03:00:00Z","feature":"standalone","tasks":["S3"],"parts":[]}"#
                .to_owned(),
            r#"{"utc":"2026-12-26T03:00:00Z","percent":3}"#.to_owned(),
            r#"{"tasks":["S4"],"parts":["#.to_owned(),
        ];
        let got = of_tasks(lines.into_iter());
        assert_eq!(got.len(), 1, "{got:?}");
        // 100 + 40 * 5/4 + 200 * 0.2/4 + 10 * 20/4, and as much again with 20 of output
        let off = (got["standalone S1"] - (210.0 + 260.0)).abs();
        assert!(off < 1e-6, "{got:?}");
    }
}
