// The partial re-run's table, one batch at a time: `l7r-gate measure fixup-reruns --lane <l7r-lane dir> [--repo <dir>] [--since ISO]
// [--until ISO]`, behind `make fixup-reruns`. After a fix-up the lane may keep, from the red attempt, the green checks that the fix-up does
// not reach or that its kind of fix cannot turn red (`land-tier-checks` `fixup-partial`), and run the others again; this shows what that
// saves, and whether a check it kept went red in the next batch.
//
// - A BATCH is one whose first `fixup` line of `lane.jsonl` falls in the window; a later `fixup` line of it adds its units.
// - THE REDS IT ANSWERED are its `fixup` lines' `units` and the `appended` units of its `owed` lines (the reds added to the one fix-up
//   while it was under way), each once, in the log's order.
// - THE FIX-UP RE-RUN is the `beside` line whose `head` is the batch's `fixed` commit (its first `fixed` line with code 0); THE RED ATTEMPT
//   the batch's last `beside` line on another head before it. Each line gives its `minutes`, and its `attempt` log is read from the
//   `attempts/` directory beside `lane.jsonl` by its file name.
// - THE RUNNER BUILD is the last `start` line with a `built` commit before the re-run's `beside` line (before the `fixup` line where there
//   is no re-run), and whether it holds each commit of [`ASKED`], by `git merge-base --is-ancestor`.
// - From the re-run's log: hooks-test's suites kept (its `kept across fix-up` lines), run (the summary's green; `-` where a red run printed
//   no summary) and unchanged, its `ran` line's shards summed and their longest; the kept suites priced at the red attempt's `ran` line (a
//   shard `<suite>.<n>` its suite's); each rust check's crates run, unchanged and kept ([`logs::Check::run`]); and rust cover's build
//   seconds (its `cover build of` lines added up), its tests and reports, and the step whole.
// - THE NEXT BATCH is the next `batch` line after this batch's own; its first gate the first `beside` log of it. It WENT RED IN A KEPT
//   CRATE OR SUITE where that log names red (`hooks-test FAILED:`, `rust-checks: <check> FAILED on`) a suite or crate this re-run kept.

pub mod logs;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_check_rounds::checks::arbiter::epoch_iso;
use l7r_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::reply;
use crate::Reply;
use logs::{plain, Check, Hooks, Spent};

// The window's start when no `--since` is given: shortly before the lane first ran a build that holds both commits of [`ASKED`].
const SINCE: &str = "2026-12-05T21:00:00Z";

// The commits a runner build is asked to hold, by the name the report gives each: the partial re-run itself, and its reading of every red a
// fix-up answered, those added while it was under way too.
const ASKED: [(&str, &str); 2] = [("T203", "40713d3ab9"), ("T222", "02cb921198")];

const USAGE: &str = "usage: l7r-gate measure fixup-reruns --lane <l7r-lane dir> [--repo <dir>] [--since ISO] [--until ISO]\n";

// One `beside` line: its minutes and its attempt log's file name.
struct Beside {
    minutes: Option<f64>,
    log: String,
}

// One batch with a fix-up in the window, as the lane's log tells it.
struct Batch {
    name: String,
    repair: String,
    reds: Vec<String>,
    fixed: Option<String>,
    red: Option<Beside>,
    rerun: Option<Beside>,
    built: Option<String>,
    // The next batch, and its first gate's log where it has one.
    next: Option<(String, Option<String>)>,
}

// The `beside` line at `e`.
fn beside(e: &Value) -> Beside {
    let log = e["attempt"].as_str().unwrap_or_default();
    Beside {
        minutes: e["minutes"].as_f64(),
        log: log.rsplit('/').next().unwrap_or_default().to_owned(),
    }
}

// The lane log's lines that are JSON, in order.
fn events(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

// The batches whose first `fixup` line falls in `window`, in that order.
fn batches(ev: &[Value], window: (f64, f64)) -> Vec<Batch> {
    let is = |e: &Value, kind: &str, batch: &str| e["event"] == kind && e["batch"] == batch;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (at, e) in ev.iter().enumerate() {
        let name = e["batch"].as_str().unwrap_or_default();
        if e["event"] != "fixup" || !seen.insert(name.to_owned()) {
            continue;
        }
        let t = epoch_iso(e["utc"].as_str().unwrap_or_default());
        if t < window.0 || t >= window.1 {
            continue;
        }
        let mut reds: Vec<String> = Vec::new();
        for r in ev
            .iter()
            .filter(|x| is(x, "fixup", name) || is(x, "owed", name))
        {
            let units = if r["event"] == "fixup" {
                &r["units"]
            } else {
                &r["appended"]
            };
            for u in units
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if !reds.iter().any(|have| have == u) {
                    reds.push(u.to_owned());
                }
            }
        }
        let fixed = ev[at..]
            .iter()
            .find(|x| is(x, "fixed", name) && x["code"] == 0)
            .and_then(|x| x["commit"].as_str())
            .map(str::to_owned);
        let sides: Vec<(usize, &Value)> = ev
            .iter()
            .enumerate()
            .filter(|(_, x)| is(x, "beside", name))
            .collect();
        let rerun = fixed
            .as_deref()
            .and_then(|f| sides.iter().find(|(_, x)| x["head"] == f));
        let until = rerun.map_or(ev.len(), |r| r.0);
        let red = sides
            .iter()
            .rev()
            .find(|(i, x)| *i < until && fixed.as_deref().is_none_or(|f| x["head"] != f));
        let built = ev[..rerun.map_or(at, |r| r.0)]
            .iter()
            .rev()
            .find_map(|x| {
                (x["event"] == "start")
                    .then(|| x["built"].as_str())
                    .flatten()
            })
            .map(str::to_owned);
        let own = ev.iter().position(|x| is(x, "batch", name)).unwrap_or(at);
        let next = ev[own..]
            .iter()
            .find(|x| x["event"] == "batch" && x["batch"] != name)
            .and_then(|x| x["batch"].as_str())
            .map(|n| {
                let log = ev
                    .iter()
                    .find(|x| is(x, "beside", n))
                    .map(|x| beside(x).log);
                (n.to_owned(), log)
            });
        out.push(Batch {
            name: name.to_owned(),
            repair: e["repair"].as_str().unwrap_or("-").to_owned(),
            reds,
            rerun: rerun.map(|r| beside(r.1)),
            red: red.map(|r| beside(r.1)),
            fixed,
            built,
            next,
        });
    }
    out
}

// Whether `built` holds `commit`, by `git merge-base --is-ancestor` in `repo`: None where git cannot say (no such commit, no git).
#[must_use]
pub fn is_ancestor(repo: &Path, commit: &str, built: &str) -> Option<bool> {
    let done = l7r_base::spawn::output(Command::new("git").arg("-C").arg(repo).args([
        "merge-base",
        "--is-ancestor",
        commit,
        built,
    ]))
    .ok()?;
    match done.status.code() {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    }
}

// A figure, or `-` where there is none.
fn or_dash<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

// Seconds to one place, or `-`.
fn secs(v: Option<f64>) -> String {
    or_dash(v.map(|s| format!("{s:.1}")))
}

// A shard sum as `N shards, S suite-s, longest L s`.
fn spent(s: Spent) -> String {
    format!(
        "{} shards, {:.1} suite-s, longest {:.1} s",
        s.shards, s.seconds, s.longest
    )
}

// The rows of one batch.
fn rows(out: &mut String, b: &Batch, lane: &Path, holds: &dyn Fn(&str, &str) -> Option<bool>) {
    let read = |log: &str| {
        plain(&std::fs::read_to_string(lane.join("attempts").join(log)).unwrap_or_default())
    };
    let _ = writeln!(
        out,
        "{}  repair {}  fixed {}",
        b.name,
        b.repair,
        b.fixed.as_deref().map_or("-", |f| &f[..f.len().min(10)])
    );
    let _ = writeln!(
        out,
        "  reds answered: {}",
        if b.reds.is_empty() {
            "-".to_owned()
        } else {
            b.reds.join("; ")
        }
    );
    let ancestry = b.built.as_deref().map_or_else(
        || "-".to_owned(),
        |built| {
            let asked: Vec<String> = ASKED
                .iter()
                .map(|(task, c)| {
                    let said = holds(c, built).map_or("?", |h| if h { "yes" } else { "no" });
                    format!("{task} {said}")
                })
                .collect();
            format!("{} ({})", &built[..built.len().min(10)], asked.join(", "))
        },
    );
    let _ = writeln!(out, "  runner build: {ancestry}");
    let _ = writeln!(
        out,
        "  minutes: red attempt {}, fix-up re-run {}",
        or_dash(b.red.as_ref().and_then(|r| r.minutes)),
        or_dash(b.rerun.as_ref().and_then(|r| r.minutes))
    );
    let Some(rerun) = &b.rerun else {
        out.push_str("  no fix-up re-run on the log yet\n");
        return;
    };
    let text = read(&rerun.log);
    let hooks: Hooks = logs::hooks(&text);
    let _ = writeln!(
        out,
        "  hooks-test: {} kept, {} run, {} unchanged; ran {}",
        hooks.kept.len(),
        or_dash(hooks.run()),
        or_dash(hooks.counts.map(|c| c.1)),
        spent(hooks.ran)
    );
    let red_ran = b
        .red
        .as_ref()
        .map(|r| logs::shards(&read(&r.log)))
        .unwrap_or_default();
    let _ = writeln!(
        out,
        "  kept suites at the red attempt: {}",
        spent(logs::priced(&red_ran, &hooks.kept))
    );
    let checks: Vec<Check> = logs::checks(&text);
    let each: Vec<String> = checks
        .iter()
        .map(|c| {
            format!(
                "{} {}/{}/{}",
                c.name,
                c.run(),
                c.unchanged.len(),
                c.kept.len()
            )
        })
        .collect();
    let _ = writeln!(
        out,
        "  rust-checks run/unchanged/kept: {}",
        if each.is_empty() {
            "-".to_owned()
        } else {
            each.join(", ")
        }
    );
    let cover = logs::cover(&text);
    let _ = writeln!(
        out,
        "  rust cover s: build {}, tests and reports {}, whole {}",
        secs(cover.build),
        secs(cover.tests),
        secs(cover.whole)
    );
    let kept_crates: BTreeSet<&String> = checks.iter().flat_map(|c| &c.kept).collect();
    let verdict = next_gate(b, &read, &hooks.kept, &kept_crates);
    let _ = writeln!(out, "  next batch's first gate: {verdict}");
}

// Whether the next batch's first gate went red in a suite or crate the fix-up's re-run kept.
fn next_gate(
    b: &Batch,
    attempt: &dyn Fn(&str) -> String,
    kept_suites: &BTreeSet<String>,
    kept_crates: &BTreeSet<&String>,
) -> String {
    match &b.next {
        None => "no later batch yet".to_owned(),
        Some((n, None)) => format!("{n}: no gate of it on the log yet"),
        Some((n, Some(log))) => {
            let next = attempt(log);
            let failed = logs::hooks(&next).failed;
            let crates: Vec<Check> = logs::checks(&next);
            let red: Vec<&str> = failed
                .iter()
                .filter(|s| kept_suites.contains(*s))
                .chain(
                    crates
                        .iter()
                        .flat_map(|c| &c.failed)
                        .filter(|c| kept_crates.contains(c)),
                )
                .map(String::as_str)
                .collect();
            if red.is_empty() {
                format!("{n}: no red in a kept crate or suite")
            } else {
                format!("{n}: RED in kept {}", red.join(", "))
            }
        }
    }
}

// The report over `lane`'s log in `window`, `holds` asked whether a runner build holds a commit.
fn report(lane: &Path, window: (f64, f64), holds: &dyn Fn(&str, &str) -> Option<bool>) -> String {
    let ev = events(&std::fs::read_to_string(lane.join("lane.jsonl")).unwrap_or_default());
    let found = batches(&ev, window);
    let mut out = format!(
        "fix-up re-runs {}..{} (a batch's first fixup line of lane.jsonl in the window; 468 T223's method): {}\n",
        stamp(window.0),
        stamp(window.1),
        found.len()
    );
    for b in &found {
        rows(&mut out, b, lane, holds);
    }
    out
}

// An epoch second as `YYYY-MM-DDTHH:MM:SSZ`.
fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds of the window, whole and after 1970"
    )]
    let (year, month, day, hour, minute, second) = l7r_base::log::civil(t as u64);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure fixup-reruns: error: {why}\n"),
        2,
    )
}

// `l7r-gate measure fixup-reruns --lane <dir> [--repo <dir>] [--since ISO] [--until ISO]`, `now` the window's end when `--until` is
// not given and `root` the repository asked of a runner build's ancestry when `--repo` is not.
#[must_use]
pub fn cli(args: &[String], root: &Path, now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--lane"),
            Spec::value("--repo"),
            Spec::value("--since"),
            Spec::value("--until"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let until = at("--until").unwrap_or(now);
    let since = at("--since").unwrap_or_else(|| epoch_iso(SINCE));
    if since <= 0.0 || until <= since {
        return usage("--since and --until take ISO UTC stamps, --since the earlier");
    }
    let lane = PathBuf::from(p.text("--lane", ""));
    if !lane.join("lane.jsonl").is_file() {
        return usage(&format!("--lane {}: no lane.jsonl there", lane.display()));
    }
    let repo = match p.text("--repo", "") {
        "" => root.to_path_buf(),
        r => PathBuf::from(r),
    };
    let holds = |commit: &str, built: &str| is_ancestor(&repo, commit, built);
    reply(report(&lane, (since, until), &holds), String::new(), 0)
}

#[cfg(test)]
mod tests;
