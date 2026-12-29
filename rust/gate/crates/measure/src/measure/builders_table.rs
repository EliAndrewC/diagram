// `make builders-table [SINCE=24h|<N>h|<ISO>] [UNTIL=<ISO>]`: a row for each task a pool tree held in the window, its time and tokens beside
// the size of its change, and how often it asked for a compile beside the compiler runs that made. The GM read such a table on 2026-12-23
// (RN-249, RN-250), put together by hand; the scripts it came from are kept in
// `docs/process/GATE_TIME_ATTRIBUTED/measurements/2026-12-23/builders-table/`.
//
// A TASK IS READ WHOLE: each hold the pool's log gives it (`take` to `release`, or to now), of any tree and before the window too. Its
// minutes are those of its holds, a stretch in which its builder had ended among them.
//
// - Turns and output tokens are the usage log's: `-` until a finished task has a line there.
// - Lines are its done commits', added and deleted together, prose left out (`task_time::sized`'s classes): `-` with no done commit.
// - What it compiled, and its hand-in, are the `Phase` lines its tree wrote while it held it (`compiled.rs`).
//
// A figure that cannot be read is `-`, never 0. All are raw, with no ratio and no target, as `sized.rs` rules.
// PROCESS: GATE_TIME_ATTRIBUTED.compile_by_crate

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{parse, Spec};
use karo_gate_measure_where::measure::shared::since_of;
use serde_json::Value;

use super::events::{git, ts};
use super::reply;
use super::task_time::sized::{class_of, parse as commits, Class};
use super::usage_log::totals;
use crate::Reply;

mod compiled;

use compiled::{Crates, Did};

const USAGE: &str =
    "usage: karo-gate measure builders-table [--root <tree>] [--since 24h|<N>h|ISO] [--until ISO]\n";
const UNREAD: &str = "-";

// A tree's hold by a task, its end none while it lasts, and how it went by the pool's log.
#[derive(Debug, Clone, PartialEq)]
struct Hold {
    task: String,
    tree: String,
    from: f64,
    to: Option<f64>,
    state: String,
    commit: Option<String>,
}

// Every hold of the pool's log, oldest first.
fn holds(log: &str) -> Vec<Hold> {
    let mut out: Vec<Hold> = Vec::new();
    let mut open: HashMap<String, usize> = HashMap::new();
    for row in log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let text = |k: &str| row[k].as_str().unwrap_or_default().to_owned();
        let (event, tree) = (text("event"), text("tree"));
        let Ok(at) = ts(&text("utc")) else { continue };
        match event.as_str() {
            "take" | "rehold" => {
                let hold = Hold {
                    task: text("detail"),
                    tree: tree.clone(),
                    from: at,
                    to: None,
                    state: "running".to_owned(),
                    commit: None,
                };
                if let Some(i) = open.insert(tree, out.len()) {
                    // a hold whose release was never written ends as its tree is taken again
                    out[i].to = Some(at);
                }
                out.push(hold);
            }
            "done" | "withdrawn" | "moot" => {
                if let Some(i) = open.get(&tree) {
                    // a withdrawn task's commit is another's, the one that had built it already
                    let own = row["commit"].as_str().filter(|_| event == "done");
                    out[*i].commit = own.map(str::to_owned);
                    out[*i].state = event;
                }
            }
            "release" => {
                if let Some(i) = open.remove(&tree) {
                    out[i].to = Some(at);
                    if out[i].state == "running" {
                        "released".clone_into(&mut out[i].state);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

// A task's row.
struct Row {
    task: String,
    trees: Vec<String>,
    state: String,
    minutes: f64,
    turns: Option<(i64, i64)>,
    // Non-test and test.
    lines: Option<(u64, u64)>,
    did: Did,
}

// The non-test and test lines of the commits `shas`, and the files they changed; none where git holds none of them.
fn sizes(root: &Path, shas: &[&str]) -> Option<((u64, u64), Vec<String>)> {
    if shas.is_empty() {
        return None;
    }
    let mut args = vec!["log", "--no-walk=unsorted", "--ignore-missing", "--numstat"];
    args.push("--format=%x1e%s%n%H");
    args.extend(shas);
    let found = commits(&git(root, &args).ok()?);
    let files: Vec<_> = found.into_iter().flat_map(|c| c.files).collect();
    let of = |class: Class| {
        let own = files.iter().filter(|(p, _, _)| class_of(p) == class);
        own.map(|(_, a, d)| a + d).sum()
    };
    let size = (of(Class::Code), of(Class::Test));
    (!files.is_empty()).then(|| (size, files.into_iter().map(|f| f.0).collect()))
}

// The report over `lo` to `hi`, `now` the end of a hold that lasts.
fn report(root: &Path, (lo, hi): (f64, f64), now: f64) -> Result<String, String> {
    let common = karo_text::layout::common_dir(root)
        .ok_or_else(|| format!("{} is in no repository", root.display()))?;
    let pool = common.join(karo_text::names::POOL_LOG);
    let log = std::fs::read_to_string(&pool).map_err(|e| format!("{}: {e}", pool.display()))?;
    let mut all = holds(&log);
    let inside = |h: &&Hold| h.from < hi && h.to.unwrap_or(now) >= lo;
    let wanted: BTreeSet<String> = all.iter().filter(inside).map(|h| h.task.clone()).collect();
    all.retain(|h| wanted.contains(&h.task) && h.from < hi);
    let mut order: Vec<&str> = Vec::new();
    for h in &all {
        if !order.contains(&h.task.as_str()) {
            order.push(&h.task);
        }
    }
    let spans: Vec<_> = all
        .iter()
        .map(|h| (h.tree.as_str(), h.from, h.to.unwrap_or(now)))
        .collect();
    let mut lines = compiled::read(&common.join("karo-events"), &spans);
    let crates = Crates::of(root);
    let used = totals::of(&common);
    let rows: Vec<Row> = order
        .iter()
        .map(|task| {
            let own: Vec<(usize, &Hold)> = all
                .iter()
                .enumerate()
                .filter(|(_, h)| h.task == *task)
                .collect();
            let shas: Vec<&str> = own
                .iter()
                .filter_map(|(_, h)| h.commit.as_deref())
                .collect();
            let size = sizes(root, &shas);
            let changed = size.as_ref().map(|(_, files)| crates.changed(files));
            let did: Vec<_> = own
                .iter()
                .map(|(i, _)| std::mem::take(&mut lines[*i]))
                .collect();
            let mut trees: Vec<String> = Vec::new();
            for (_, h) in &own {
                let name = h.tree.rsplit('/').next().unwrap_or_default().to_owned();
                if !trees.contains(&name) {
                    trees.push(name);
                }
            }
            Row {
                task: (*task).to_owned(),
                trees,
                state: own.last().map(|(_, h)| h.state.clone()).unwrap_or_default(),
                minutes: own
                    .iter()
                    .map(|(_, h)| h.to.unwrap_or(now) - h.from)
                    .sum::<f64>()
                    / 60.0,
                turns: used.get(*task).copied(),
                lines: size.map(|s| s.0),
                did: compiled::did(&did, &crates, changed.as_ref()),
            }
        })
        .collect();
    Ok(render(&rows))
}

fn render(rows: &[Row]) -> String {
    let mut out = "| task | tree | state | minutes | turns | output tokens | lines non-test / test | compile requests / compiler runs | compile min, waits counted (longest) | min waiting for a compiler place | crates rebuilt / expected | min building our own tools | hand-in min |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n".to_owned();
    let or = |x: Option<String>| x.unwrap_or_else(|| UNREAD.to_owned());
    for r in rows {
        let d = &r.did;
        let _ = writeln!(
            out,
            "| {} | {} | {} | {:.0} | {} | {} | {} | {} / {} | {:.1} ({:.1}) | {:.1} | {} / {} | {:.1} | {} |",
            r.task,
            r.trees.join(", "),
            r.state,
            r.minutes,
            or(r.turns.map(|t| t.0.to_string())),
            or(r.turns.map(|t| t.1.to_string())),
            or(r.lines.map(|(code, test)| format!("{code} / {test}"))),
            d.requests,
            d.runs,
            d.compile,
            d.longest,
            d.waiting,
            or(d.rebuilt.map(|n| n.to_string())),
            or(d.expected.map(|n| n.to_string())),
            d.tools,
            or(d.hand_in.map(|m| format!("{m:.1}"))),
        );
    }
    let sum = |f: &dyn Fn(&Did) -> usize| rows.iter().map(|r| f(&r.did)).sum::<usize>();
    let known = || {
        rows.iter()
            .filter_map(|r| r.did.rebuilt.zip(r.did.expected))
    };
    let done = rows.iter().filter(|r| r.state == "done");
    let unread = done.filter(|r| r.did.expected.is_none()).count();
    let _ = write!(
        out,
        "\n{} tasks: {} compile requests made {} compiler runs; where both crate counts are known, {} rebuilt and {} expected.\nDONE UNREAD {unread} (done tasks whose expected crates could not be read)\n{NOTES}",
        rows.len(),
        sum(&|d| d.requests),
        sum(&|d| d.runs),
        known().map(|k| k.0).sum::<usize>(),
        known().map(|k| k.1).sum::<usize>(),
    );
    out
}

const NOTES: &str = "- A request is one `make builder-checks` or `make rust-test` that compiled something; a later call that only followed it is not another. Its runs are the compiler's, a run that found nothing to compile left out.\n- Crates are our own, outside ones in neither count, each once a run. Expected are those of them that the task's change calls for: a crate its commit changed, or one built on such a crate, at its first build in the hold and again after each change. The rest were rebuilt for another reason: a new base, a lost build, other features.\n- `-` is what could not be read: a task with no done commit yet, or a day before the compile lines named their crates.\n";

// `karo-gate measure builders-table ...`.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let p = match parse(args, &["--root", "--since", "--until"].map(Spec::value)) {
        Ok(p) => p,
        Err(why) => {
            let said = format!("{USAGE}karo-gate measure builders-table: error: {why}\n");
            return reply(String::new(), said, 2);
        }
    };
    let window = || {
        let lo = ts(&since_of(p.text("--since", "24h"), now)?)?;
        let until = p.text("--until", "");
        let hi = if until.is_empty() { now } else { ts(until)? };
        if lo >= hi {
            return Err("SINCE is not before UNTIL".to_owned());
        }
        Ok((lo, hi))
    };
    match window().and_then(|w| report(Path::new(p.text("--root", ".")), w, now)) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("builders-table: {}\n", why), 1),
    }
}

#[cfg(test)]
mod tests;
