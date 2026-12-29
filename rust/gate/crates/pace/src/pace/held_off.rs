// THE MINUTES A TASK WAS RIGHTLY PUT ASIDE (S2717), left out of [`super::minutes::BETWEEN`] and told beside it: what is left there is a wait
// that nothing asked for. S1092, a trial that needs twenty finished tasks, lay three days so and hid S2465's 99.6 minutes in one mean.
//
// A hold begins where the lane's log says that a task's builder stopped too early or built it and waits (a `run-early` move, the queue
// crate's `policy::early`), or where `make builder-done WAITS=` wrote a wait on `staging`. It ends with the first of: the task's next hold,
// its next brief, a change of the task's own text where the move kept how it read, notes folded into it aside, and the hold's own reason
// gone - the time it names has passed and `develop` holds every task and lane repair it names; or, where it names neither, [`UNNAMED_S`].
// These are the queue's own ends, but for a repair closed in a way that no log dates, whose hold counts for nothing. Of a task whose file was never closed no landing is found, and the brief ends it.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::BTreeMap;
use std::path::Path;

use karo_os::iso::parse;
use karo_records::features::task_view::FOLDED;
use karo_text::names::{is_key, lane_dir, LANE_LOG, POOL_LOG};
use serde_json::Value;

use super::finished::{self, branch, closings, Closings, Done};
use super::{git, lines, minutes, promotion, utc};

// How long a hold that names nothing stands: the queue crate's `EARLY_S`, which a test here holds equal. That crate is not built for one number.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
pub const UNNAMED_S: f64 = 4.0 * 3600.0;

// A hold of the task whose file is `task`: when it began, the time it names, the files of the tasks it waits for, a repair's
// `r673.md` among them, and whether it kept how the task read.
struct Hold {
    task: String,
    from: f64,
    until: f64,
    on: Vec<String>,
    reads: bool,
}

// The files of the tasks that `said` names, `499 T56, T57` or `standalone S128, F499.T56`; `key` is the feature of a `T` with none before it.
fn files(said: &str, key: &str) -> Vec<String> {
    let mut key = key;
    let mut out = Vec::new();
    for w in said.split([' ', ',']).filter(|w| !w.is_empty()) {
        if is_key(w) {
            key = w;
        } else if w.starts_with('T') {
            out.push(finished::file(key, w));
        } else {
            out.push(format!("{w}.md"));
        }
    }
    out
}

// The lines of the log `at` that hold `token`, each with its time.
fn logged(at: &Path, token: &str) -> Vec<(f64, Value)> {
    let bytes = std::fs::read(at).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let of = text.lines().filter(|l| l.contains(token));
    let of = of.filter_map(|l| serde_json::from_str::<Value>(l).ok());
    of.filter_map(|v| Some((parse(v["utc"].as_str()?)?, v)))
        .collect()
}

// The holds that the lane's log tells.
fn early(common: &Path) -> Vec<Hold> {
    let all = logged(&lane_dir(common).join(LANE_LOG), "\"run-early\"");
    let one = |(from, v): (f64, Value)| {
        let on = files(v["after"].as_str().unwrap_or_default(), "");
        let bound = if on.is_empty() {
            from + UNNAMED_S
        } else {
            from
        };
        let until = v["until"].as_str().and_then(parse).unwrap_or(bound);
        let task = files(v["task"].as_str()?, "").pop()?;
        Some(Hold {
            task,
            from,
            until,
            on,
            reads: v["reads"].is_string(),
        })
    };
    all.into_iter().filter_map(one).collect()
}

// Those that a commit on `staging` wrote: `waits: 523 T45 on T20, its tree freed`.
fn written(common: &Path) -> Vec<Hold> {
    let on = branch(common);
    let words = ["log", &on, "--grep=^waits: ", "--format=%ct %s"];
    let said = git(common, &words).unwrap_or_default();
    let one = |l: &str| {
        let (at, subject) = l.split_once(" waits: ")?;
        let (tasks, on) = subject
            .strip_suffix(", its tree freed")?
            .split_once(" on ")?;
        let from: f64 = at.parse().ok()?;
        let on = files(on, tasks.split(' ').next()?);
        let holds = files(tasks, "").into_iter().map(move |task| Hold {
            task,
            from,
            until: from,
            on: on.clone(),
            reads: false,
        });
        Some(holds)
    };
    said.lines().filter_map(one).flatten().collect()
}

// When the own text of a task held off changed on `staging`, by its file: a note folded into it is no change.
fn changed(common: &Path, holds: &[Hold], since: &str) -> Vec<(f64, String)> {
    let kept: Vec<&str> = holds.iter().filter(|h| h.reads).map(|h| &*h.task).collect();
    let (on, since) = (branch(common), format!("--since={since}"));
    let mut words = vec!["log", &on, "--no-merges", "--no-renames", &since];
    words.extend(["--format=%x01%H %ct", "--name-only", "--"]);
    let paths: Vec<String> = kept.iter().map(|f| place(f)).collect();
    if paths.is_empty() {
        return Vec::new();
    }
    words.extend(paths.iter().map(String::as_str));
    let text = |rev: &str, path: &str| {
        let said = git(common, &["show", &format!("{rev}:{path}")]).unwrap_or_default();
        let own = said
            .lines()
            .filter(|l| !l.starts_with(FOLDED) && !l.is_empty());
        own.map(str::to_owned).collect::<Vec<_>>()
    };
    let mut out = Vec::new();
    for (hash, at, files) in finished::parsed(&git(common, &words).unwrap_or_default()) {
        for path in files {
            let name = path.rsplit('/').next().unwrap_or_default();
            let its = kept.contains(&name);
            if its && text(&hash, &path) != text(&format!("{hash}^"), &path) {
                out.push((at.parse().unwrap_or_default(), name.to_owned()));
            }
        }
    }
    out
}

// Where the open task's file `name` stands: a feature's is under its own folder, whose name is not known here.
fn place(name: &str) -> String {
    if name.starts_with('F') {
        "specs/open/features".to_owned()
    } else {
        format!("specs/open/standalone-tasks/{name}")
    }
}

// What the lane repairs named by holds ended with, each as a file: the last commit handed in for one, which lands as a closed task does, and
// when one was closed as moot, with nothing to land.
fn mended(common: &Path) -> (BTreeMap<String, String>, BTreeMap<String, f64>) {
    let (mut commits, mut moot) = (BTreeMap::new(), BTreeMap::new());
    for (at, v) in logged(&common.join(POOL_LOG), "\"repair_of\"") {
        let name = format!("{}.md", v["repair_of"].as_str().unwrap_or_default());
        if let (true, Some(c)) = (v["event"] == "done", v["commit"].as_str()) {
            commits.insert(name, c.to_owned());
        } else if v["event"] == "moot" {
            moot.insert(name, at);
        }
    }
    (commits, moot)
}

// What tells when a thing waited for was there: the tasks closed and repairs answered by their commits, `develop`'s moves, and the repairs closed
// as moot.
#[derive(Default)]
struct Landings {
    closed: Closings,
    log: promotion::Log,
    moot: BTreeMap<String, f64>,
}

// When `develop` took the commit that closed the file `task`, or answered the repair. A task that none is known for has not landed. A repair
// with neither a commit nor a moot line may be closed in a way that no log dates: the wait for it is told as one, never as held.
fn landed(common: &Path, by: &Landings, task: &str) -> f64 {
    let Some((hash, _)) = by.closed.iter().find(|(_, n)| n.iter().any(|f| f == task)) else {
        let unknown = if task.starts_with('r') {
            f64::MIN
        } else {
            f64::MAX
        };
        return by.moot.get(task).copied().unwrap_or(unknown);
    };
    let holds = |v: &Value| {
        let asked = ["merge-base", "--is-ancestor", hash, promotion::end(v)];
        git(common, &asked).is_ok()
    };
    let moves = &by.log.moves;
    let first = moves.partition_point(|(_, v)| !holds(v));
    moves.get(first).map_or(f64::MAX, |(at, _)| *at)
}

// The minutes in which each of `done` stood held off, taken out of those between its builders and kept beside them.
pub fn leave_out(common: &Path, done: &mut [Done], now: f64) {
    let lay = |d: &Done| d.clock.as_ref().is_some_and(|c| c.between > 0.0);
    let own: Vec<String> = done
        .iter()
        .filter(|d| lay(d))
        .flat_map(Done::files)
        .collect();
    let mut holds = early(common);
    holds.extend(written(common));
    holds.retain(|h| own.contains(&h.task));
    let Some(first) = holds.iter().map(|h| h.from).reduce(f64::min) else {
        return;
    };
    let briefs = logged(&common.join(POOL_LOG), "\"brief\"");
    // a lane repair's brief names the tasks it repairs, and is none of theirs
    let briefs = briefs.iter().filter(|(_, v)| v["repair"].is_null());
    let mut ends: Vec<(f64, String)> = briefs
        .flat_map(|(at, v)| {
            let of = files(v["detail"].as_str().unwrap_or_default(), "");
            of.into_iter().map(|t| (*at, t))
        })
        .collect();
    ends.extend(holds.iter().map(|h| (h.from, h.task.clone())));
    let since = utc(first - lines::BACK_S);
    let changes = changed(common, &holds, &since);
    // read only where a hold waits for a landing, as few do
    let mut landings = Landings::default();
    if holds.iter().any(|h| !h.on.is_empty()) {
        landings.closed = closings(common, ("develop", &since)).unwrap_or_default();
        landings.log = promotion::log(common, now).unwrap_or_default();
        let (commits, moot) = mended(common);
        for (repair, commit) in commits {
            landings.closed.entry(commit).or_default().push(repair);
        }
        landings.moot = moot;
    }
    for d in done {
        let (files, last) = (d.files(), parse(&d.utc).unwrap_or(now));
        let Some(clock) = &mut d.clock else { continue };
        let of_it = holds.iter().filter(|h| files.contains(&h.task));
        let span = |h: &Hold| {
            let reason = h.on.iter().map(|t| landed(common, &landings, t));
            let reason = reason.fold(h.until, f64::max);
            let read = changes.iter().filter(|_| h.reads);
            let next = ends.iter().chain(read);
            let next = next.filter(|(at, t)| *at > h.from && *t == h.task);
            let end = next.map(|(at, _)| *at).fold(reason.min(last), f64::min);
            (h.from, end)
        };
        let held = minutes::held(of_it.map(span).collect()) / 60.0;
        clock.put_aside(held);
    }
}
