// A FEATURE'S FINDINGS, `found.jsonl` in its folder: what a check found and did not mend, each row `open` until it is filed as a task or
// settled with a reason. `make found-list` and `make found-close` (`karo-gate record found list|close`).

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::{first_chars, flag, reply};
use karo_gate_core::Reply;
use serde_json::{json, Value};

fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn is_open(row: &Value) -> bool {
    row["status"].as_str().unwrap_or("open") == "open"
}

fn is_task(task: &str) -> bool {
    let bare = task
        .strip_prefix("385 ")
        .or_else(|| task.strip_prefix("405 "))
        .unwrap_or(task);
    bare.strip_prefix('T')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// The form a row is settled in as no defect, which each of its refusals prints.
const NO_DEFECT_FORM: &str =
    "WHY=\"not a defect (docs/process/feature-work/part-2.md): <the checker> ruled <the ruling the finding states>\"";
// The file holding the rule on what a defect is, which the form names.
const RULE: &str = "docs/process/feature-work/part-2.md";
// A finding's own words that rule it no defect.
const RULED: [&str; 3] = ["no defect", "not a defect", "needs no fix"];

// Close the numbered rows (1-based, file order): filed as `task`, or settled with `why`, refusing a row already closed.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn close_rows(
    rows: &mut [Value],
    numbers: &[usize],
    task: &str,
    why: &str,
    when: &str,
) -> Result<usize, String> {
    if task.is_empty() == why.is_empty() {
        return Err("one of TASK=<id> (filed) or WHY=\"<reason>\" (settled) - make found-close F=<n> ROWS=3,7 TASK=<id>".to_owned());
    }
    if numbers.is_empty() {
        return Err(
            "no rows named - make found-close F=<n> ROWS=3,7 (the numbers make found-list prints)"
                .to_owned(),
        );
    }
    if !task.is_empty() && !is_task(task) {
        return Err(format!("TASK= names a task id - T61, or 385 T12 / 405 T17 (the GM's routing names those two features only) - not '{task}'"));
    }
    // A finding is settled only where it no longer holds, since one that still holds is filed as a task, or where its checker
    // ruled it no defect: that one could otherwise be neither filed nor settled. The ruling is the checker's and never the
    // closer's, so the finding itself must state it; a reply quoted in the reason is the closer's words.
    let lower = why.to_lowercase();
    let long = why.split_whitespace().count() >= 6;
    let measured = lower.starts_with("no longer holds") && long;
    let no_defect = lower.starts_with("not a defect");
    if !why.is_empty() && !measured && !no_defect {
        return Err(format!("WHY= starts \"no longer holds\" and records what was measured against the current file (a finding that still holds is filed as a task), or {NO_DEFECT_FORM}"));
    }
    if no_defect && !(long && why.contains(RULE)) {
        return Err(format!(
            "WHY=\"not a defect ...\" names {RULE} and the ruling: {NO_DEFECT_FORM}"
        ));
    }
    for n in numbers {
        if !(1..=rows.len()).contains(n) {
            return Err(format!("no row {n} (the file has {})", rows.len()));
        }
        if !is_open(&rows[n - 1]) {
            return Err(format!(
                "row {n} is already {}",
                rows[n - 1]["status"].as_str().unwrap_or("")
            ));
        }
        let finding = rows[n - 1]["finding"].as_str().unwrap_or("").to_lowercase();
        let ruled = RULED.iter().any(|r| finding.contains(r));
        if no_defect && !ruled {
            return Err(format!("row {n}'s finding carries no ruling of no defect (\"no defect\", \"not a defect\", \"needs no fix\"), so it is filed as a task (TASK=<id>), or settled \"no longer holds\" where it no longer holds"));
        }
    }
    for n in numbers {
        let row = &mut rows[n - 1];
        if task.is_empty() {
            row["status"] = json!("settled");
            row["why"] = json!(why);
        } else {
            row["status"] = json!("filed");
            row["task"] = json!(task);
        }
        row["closed_utc"] = json!(when);
    }
    Ok(numbers.len())
}

fn found_list(rows: &[Value], path: &Path) -> String {
    let mut out = String::new();
    let open: Vec<(usize, &Value)> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| is_open(r))
        .collect();
    for (i, row) in &open {
        let field = |k: &str| row[k].as_str().unwrap_or("?").to_owned();
        let _ = writeln!(
            out,
            "{:3}  {}  {}  {}",
            i + 1,
            field("check"),
            field("file"),
            first_chars(row["finding"].as_str().unwrap_or(""), 160)
        );
    }
    let _ = writeln!(
        out,
        "found: {} open of {} row(s) in {}",
        open.len(),
        rows.len(),
        path.display()
    );
    out
}

// `record found list|close --feature <dir> ...`: a feature's findings, each `open` until filed as a task or settled.
pub fn cli(args: &[String]) -> Reply {
    let (verb, feature) = (
        args.first().map_or("", String::as_str),
        flag(args, "--feature"),
    );
    if !matches!(verb, "list" | "close") || feature.is_empty() {
        return reply(String::new(), "usage: karo-gate record found list|close --feature <dir> [--rows 3,7] [--task T61] [--why \"...\"]\n".to_owned(), 2);
    }
    let path = Path::new(feature).join("found.jsonl");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let parsed: Result<Vec<Value>, _> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect();
    let Ok(mut rows) = parsed else {
        return reply(
            String::new(),
            format!("found: {} does not parse\n", path.display()),
            1,
        );
    };
    if verb == "list" {
        // The notes a check listed and did not file are counted here, so that a session listing a feature's findings
        // meets them, but never among the open rows.
        let noted = path.with_file_name("noted.jsonl");
        let mut said = found_list(&rows, &path);
        if let Ok(text) = std::fs::read_to_string(&noted) {
            let n = text.lines().filter(|l| !l.trim().is_empty()).count();
            let _ = writeln!(
                said,
                "noted: {n} note(s) listed, not filed, in {}",
                noted.display()
            );
        }
        return reply(said, String::new(), 0);
    }
    let compact = flag(args, "--rows").replace(' ', "");
    let numbers: Result<Vec<usize>, _> = compact
        .split(',')
        .filter(|x| !x.is_empty())
        .map(str::parse)
        .collect();
    let (task, why) = (flag(args, "--task"), flag(args, "--why"));
    let closed = numbers
        .map_err(|_| format!("ROWS= is a list of numbers, not {compact}"))
        .and_then(|n| close_rows(&mut rows, &n, task, why, &now_utc()));
    let count = match closed {
        Ok(count) => count,
        Err(why) => return reply(String::new(), format!("found: refused - {why}\n"), 2),
    };
    let body: String = rows
        .iter()
        .map(|r| karo_gate_core::logs::one_line_utf8(r) + "\n")
        .collect();
    if let Err(why) = std::fs::write(&path, body) {
        return reply(String::new(), format!("found: {why}\n"), 1);
    }
    let what = if task.is_empty() {
        "settled".to_owned()
    } else {
        format!("filed as {task}")
    };
    reply(
        format!("found: {count} row(s) {what} in {}\n", path.display()),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
