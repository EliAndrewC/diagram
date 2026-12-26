// PROMOTION, from `staging` to `develop` (`make check-tier`), judged by the changes it carried and never by the length of a run. The GM,
// 2026-12-26: "greater build efficiency means more changes in each promotion, so theoretically promotion might get "worse" in terms of taking
// longer because of greater efficiency", which must not lead to builders made slower so that promotion looks faster. So two figures, each a change's:
//
// - [`COMPILE`], the minutes of promotion's builds in the look's hours, red runs and searches with them, over the changes with Rust in them that
//   reached `develop` in those hours;
// - [`WAIT`], the minutes from a change's landing on `staging` to its reaching `develop`, the mean of all that arrived: what a growing batch harms.
//
// Beside them stand the finished tasks that landed on `develop` an hour, for a stage is not judged without the whole way.
//
// The moves are the lane log's `moved` lines. A change is a commit of `staging`'s own line, a merge as one, that touched more than `specs/`. One
// taken out again, and the revert that did it, are none; its repair is a change of its own, whose wait begins at its own landing.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::BTreeSet;
use std::path::Path;

use l7r_text::names::lane_dir;
use serde_json::{json, Value};

use super::figures::Spent;
use super::finished::{self, Closings, Commit, Done};
use super::git;
use super::lines::Line;

pub const COMPILE: &str = "compile-min-a-change";
pub const WAIT: &str = "wait-to-develop-min";
// The changes that waited longest, kept in the row for the page.
// PROCESS: NONE - how much a page prints
const LONGEST: usize = 10;

// The field of the look's row that counts the changes `figure` is a mean of; none for a figure that is not promotion's.
#[must_use]
pub fn over(figure: &str) -> Option<&'static str> {
    match figure {
        COMPILE => Some("code"),
        WAIT => Some("changes"),
        _ => None,
    }
}

// A change on `staging`, and when it landed there.
struct Change {
    at: f64,
    commit: Commit,
}

impl Change {
    fn rust(&self) -> bool {
        let built = |f: &String| {
            let kind = Path::new(f)
                .extension()
                .is_some_and(|e| e == "rs" || e == "toml");
            f.starts_with("rust/") && kind
        };
        self.commit.2.iter().any(built)
    }

    fn minutes(&self, until: f64) -> f64 {
        ((until - self.at) / 60.0).max(0.0)
    }
}

// The lane log's lines of a move to `develop` up to `now`, the oldest first, and the commits taken out of `staging` with their reverts. None
// where the log cannot be read.
fn log(common: &Path, now: f64) -> Option<(Vec<(f64, Value)>, BTreeSet<String>)> {
    let bytes = std::fs::read(lane_dir(common).join("lane.jsonl")).ok()?;
    let (mut moves, mut out) = (Vec::new(), BTreeSet::new());
    // most lines are of something else, and are told so by their text
    let wanted = |l: &&str| {
        ["\"moved\"", "\"eject\"", "\"revert\""]
            .iter()
            .any(|e| l.contains(e))
    };
    for l in String::from_utf8_lossy(&bytes).lines().filter(wanted) {
        let v: Value = serde_json::from_str(l).unwrap_or_default();
        let names: &[&str] = match v["event"].as_str() {
            Some("moved") => {
                let at = v["utc"].as_str().and_then(l7r_os::iso::parse);
                moves.extend(at.filter(|t| *t < now).map(|t| (t, v)));
                continue;
            }
            Some("eject") => &["change", "revert"],
            Some("revert") => &["reverted", "to"],
            _ => continue,
        };
        out.extend(
            names
                .iter()
                .filter_map(|k| v[k].as_str().map(str::to_owned)),
        );
    }
    Some((moves, out))
}

// The changes of `range`, those in `out` left out.
fn changes(common: &Path, range: &str, out: &BTreeSet<String>) -> Result<Vec<Change>, String> {
    let words = [
        "log",
        range,
        "--first-parent",
        "--diff-merges=first-parent",
        "--format=%x01%H %ct %s",
        "--name-only",
    ];
    let one = |(hash, rest, files): Commit| {
        let (at, subject) = rest.split_once(' ')?;
        let real = files.iter().any(|f| !f.starts_with("specs/")) && !out.contains(&hash);
        let at = at.parse().ok()?;
        let commit = (hash, subject.to_owned(), files);
        real.then_some(Change { at, commit })
    };
    let all = finished::parsed(&git(common, &words)?);
    Ok(all.into_iter().filter_map(one).collect())
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

// What promotion did from `since` to `now`, by the lane's log of `common` and the build `lines`: the two figures, each left out where no
// change bears it, with what they are made of; and what of its inputs is gone. The seconds of each crate it compiled are added to `spent`.
#[must_use]
pub fn read(
    common: &Path,
    (lines, closings): (&[Line], &Closings),
    (since, now): (f64, f64),
    spent: &mut Spent,
) -> (Value, Option<&'static str>) {
    let (mut compiled, mut builds) = (0.0, 0);
    for l in lines
        .iter()
        .filter(|l| l.from >= since && l.in_promotion() && l.is("build"))
    {
        compiled += l.took() / 60.0;
        builds += 1;
        for (u, secs) in l.compiled() {
            spent.add(COMPILE, u, secs, &l.run.unwrap_or_default().to_string());
        }
    }
    let Some((moves, out)) = log(common, now) else {
        return (Value::Null, Some("promotion's moves (l7r-lane/lane.jsonl)"));
    };
    // a move that git cannot read any more loses its own changes and no others
    let (mut carried, mut lost, mut moved) = (Vec::new(), false, 0);
    for (at, v) in moves.iter().filter(|(at, _)| *at >= since) {
        moved += 1;
        let end = |k: &str| v[k].as_str().unwrap_or_default();
        match changes(
            common,
            &format!("{}..{}", end("from"), end("snapshot")),
            &out,
        ) {
            Ok(all) => carried.extend(all.into_iter().map(|c| (c.minutes(*at), c))),
            Err(_) => lost = true,
        }
    }
    carried.sort_by(|a, b| b.0.total_cmp(&a.0));
    let code = carried.iter().filter(|(_, c)| c.rust()).count();
    let last = moves.last().and_then(|(_, v)| v["snapshot"].as_str());
    let after = last.map(|s| format!("{s}..{}", finished::branch(common)));
    let left = after
        .and_then(|r| changes(common, &r, &out).ok())
        .unwrap_or_default();
    let left: Vec<f64> = left
        .iter()
        .filter(|c| c.at < now)
        .map(|c| c.minutes(now))
        .collect();
    let longest: Vec<String> = carried
        .iter()
        .take(LONGEST)
        .map(|(m, c)| {
            format!(
                "{m:.0} min: {} {}",
                c.commit.0.get(..10).unwrap_or_default(),
                c.commit.1
            )
        })
        .collect();
    let mut row = json!({"moves": moved, "changes": carried.len(), "code": code, "builds": builds, "compile_min": compiled,
        "waiting": left.len(), "waiting_longest": left.iter().copied().fold(0.0, f64::max), "longest": longest});
    if code > 0 {
        row[COMPILE] = json!(compiled / count(code));
    }
    if !carried.is_empty() {
        let all: f64 = carried.iter().map(|(m, _)| m).sum();
        row[WAIT] = json!(all / count(carried.len()));
    }
    let commits: Vec<Commit> = carried.into_iter().map(|(_, c)| c.commit).collect();
    row["tasks_an_hour"] = json!(
        count(landed(common, (&commits, closings), (since, now))) * 3600.0 / (now - since).max(1.0)
    );
    let lacks = if lost || moved == 0 && builds > 0 {
        Some("promotion's moves (l7r-lane/lane.jsonl)")
    } else if code > 0 && builds == 0 {
        Some("promotion's builds (make check-tier in l7r-events/*.jsonl)")
    } else {
        None
    };
    (row, lacks)
}

// How many of the tasks finished from a day before `since` have their commit among `carried`.
fn landed(
    common: &Path,
    (carried, closings): (&[Commit], &Closings),
    (since, now): (f64, f64),
) -> usize {
    let hours = (super::utc(since - super::lines::BACK_S), super::utc(now));
    let done = finished::between(common, (&hours.0, &hours.1));
    let here = |d: &&Done| !d.change(carried, closings).0.is_empty();
    done.iter().filter(here).count()
}

// What the look `row` saw of promotion, in words; none for a look that did not read it.
#[must_use]
pub fn said(row: &Value) -> Option<String> {
    let p = &row["promotion"];
    let changes = p["changes"].as_u64()?;
    Some(format!(
        "{changes} changes reached develop in {} moves, {} with Rust in them, {:.1} finished tasks an hour",
        p["moves"],
        p["code"],
        p["tasks_an_hour"].as_f64().unwrap_or_default()
    ))
}
