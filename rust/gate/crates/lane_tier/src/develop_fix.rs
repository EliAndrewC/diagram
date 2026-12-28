// `make develop-fix C= CRATE=|SUITE= REASON= [BATCH=] [SKIP_CHECK=]`: a fix that stands on `staging` put onto `develop` at once. It is for the
// fix of what stops promotion, a test that fails by chance or a plain bug alike: such a fix would otherwise wait on `staging` behind the
// very thing it mends.
//
// 1. The ask is read. The lane's log must show promotion stopped (`develop_fix/stopped.rs`): a red run of each snapshot `BATCH=` names, or
//    with none named, no move of `develop` for half an hour while a change waited. `C=` names the fix: a commit of `staging`, not ejected
//    there, that `develop` does not hold, by ancestry or as a copy. `SKIP_CHECK=` names the one check of promotion's that is itself broken,
//    where the log shows it so. Nothing else can be left out, the fix's own tests least of all:
//    those of the crates `CRATE=` names, and the hook suites `SUITE=` names for a fix that is in no crate.
// 2. The fix is picked alone onto `develop`'s tip in a standing scratch tree, promotion going on meanwhile.
// 3. Its tests run there on the critical path: each crate `CRATE=` names, afresh, since a kept green says nothing of a chance test, then
//    promotion's own checks. `rust-changed` among those tests every crate whose own files the fix changed, so a crate left out of
//    `CRATE=` is tested too. The first red ends the command with nothing moved; a check another live run's lock refused is none, and is
//    asked again (`snapshot/leftover.rs`). The check `SKIP_CHECK=` names is not run here. Where `develop` took code meanwhile the fix is picked
//    and tested again on the new tip ([`TRIES`]).
// 4. Promotion's runner is stopped at once, since it takes another writer's move of `develop` under its snapshot as an error, and the
//    snapshot in flight lacks the fix. `staging` takes the new commit, `develop` is moved to it (`fast_track::put`), and the runner is
//    started again whatever came of the move. A skipped check is written down as owed before the move, and promotion's runner runs it
//    once it works again and takes the fix back out where it is red (`snapshot/skipped.rs`). A filing of documents that moved `develop` meanwhile has the fix picked again, untested.
// 5. One `develop-fix` line is written, one `owed` line that the session passes on to the GM, who is asked nothing, and the tools'
//    refresh started, as at any move of `develop`. Main takes nothing here.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_land_base::branches::{self, short, Swap, DEVELOP, STAGING};
use l7r_gate_land_base::scratch_tree::standing;
use l7r_gate_land_carry::pick_copy;
use l7r_gate_land_filing::fast_track;
use serde_json::json;

use crate::git::git;
use crate::log;
use crate::snapshot::{skipped, unrefused as run_held, REPORTED};
use crate::tier::{at, line, lines};

// The lane log's event of a fix put onto `develop`.
pub const EVENT: &str = "develop-fix";

// How often the fix is tested where `develop` takes code meanwhile, and how often it is picked again where a filing wins the swap.
// PROCESS: GUESS
const TRIES: usize = 3;

const USAGE: &str = "make develop-fix C=<the fix's commit on staging> CRATE=\"<crate dir> ...\" and/or SUITE=\"<hook suite> ...\" REASON=\"<the cause, and why the fix would wait behind it, two words or more>\" [BATCH=\"<check-n> ...\"] [SKIP_CHECK=<check>] - CRATE= and SUITE= name the crates and the hook suites whose tests cover the fix, BATCH= the snapshots of promotion the fault turned red (none where it hangs or stands still), SKIP_CHECK= the one check of promotion's that is itself broken";

// What the command was given, each word as `make` exports it.
pub struct Ask {
    pub change: String,
    pub batches: String,
    pub crates: String,
    // The hook suites that cover it, for a fix in no crate.
    pub suites: String,
    pub reason: String,
    // The one broken check left out, empty for none.
    pub skip: String,
}

// What it reads and calls, handed in so that a test drives it.
pub struct Fix<'a> {
    // The clone's git common directory.
    pub common: &'a Path,
    // The tree the command was run in.
    pub cwd: &'a Path,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    // Promotion's own checks, the knob `check-tier-checks`.
    pub checks: &'a [String],
    // One check run in a tree, its output appended to the attempt file: `snapshot::make` in production.
    pub make: &'a dyn Fn(&Path, &str, &Path) -> i32,
    // Promotion's runner stopped at once: whether one ran.
    pub pause: &'a dyn Fn() -> Result<bool, String>,
    // It started again.
    pub resume: &'a dyn Fn() -> Reply,
    // The tools' refresh, started when `develop` moves: `snapshot::tools` in production.
    pub refresh: &'a dyn Fn(&Path),
}

// A refusal: its exit and its words.
struct No(i32, String);

impl From<String> for No {
    fn from(why: String) -> Self {
        Self(1, why)
    }
}

// The ask as it was read: the fix's whole sha, and the words of `BATCH=` and `CRATE=`.
struct Read {
    sha: String,
    batches: Vec<String>,
    crates: Vec<String>,
    suites: Vec<String>,
    skip: Option<String>,
}

// Where the fix went: `develop`'s tips before and after, and `staging`'s after.
struct Moved {
    from: String,
    to: String,
    staging: String,
}

// `make develop-fix` (the file's opening comment).
#[must_use]
pub fn develop_fix(f: &Fix, ask: &Ask) -> Reply {
    match steps(f, ask) {
        Ok(stdout) => Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(No(code, why)) => Reply {
            stdout: String::new(),
            stderr: format!("develop-fix: {why}\n"),
            code,
        },
    }
}

fn steps(f: &Fix, ask: &Ask) -> Result<String, No> {
    let read = asked(f, ask)?;
    let began = (f.now)();
    let attempt = attempt(f.common, &read.sha)?;
    let aside = standing(f.cwd, DEVELOP)?;
    let on = tested(f, &read, aside.at(), &attempt)?;
    let (moved, resumed) = paused(f, &read, aside.at(), &on)?;
    let minutes = (((f.now)() - began) / 6.0).round() / 10.0;
    line(
        f.common,
        EVENT,
        &json!({"change": read.sha, "from": moved.from, "to": moved.to, "staging": moved.staging,
                "batches": read.batches, "crates": read.crates, "suites": read.suites, "reason": ask.reason.trim(),
                "skipped": read.skip, "minutes": minutes, "attempt": attempt.to_string_lossy()}),
    )?;
    told(f, &read, &moved, ask.reason.trim())?;
    (f.refresh)(f.common);
    Ok(format!(
        "develop-fix: {} is on develop as {} (from {}), tested and moved in {minutes} min; staging {} holds it\n{resumed}",
        short(&read.sha),
        short(&moved.to),
        short(&moved.from),
        short(&moved.staging)
    ))
}

// The `owed` line that has the session tell the GM, whoever ran the command.
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.gm_told_each_time
fn told(f: &Fix, read: &Read, moved: &Moved, reason: &str) -> Result<(), String> {
    let left = read.skip.as_ref().map_or_else(
        || "and every check of promotion's".to_owned(),
        |c| format!("and every check of promotion's but {c}, which is broken: promotion runs it on the fix as soon as it works again, and takes the fix back out if it is red"),
    );
    let said = format!(
        "lane: TELL THE GM, and wait for nothing: the fix {} went onto develop ({}) ahead of its turn, since it mends what stopped promotion - {reason}. Its own tests ran first, {left}",
        short(&read.sha),
        short(&moved.to)
    );
    let id = format!("{EVENT}-{}", short(&read.sha));
    line(
        f.common,
        "owed",
        &json!({"id": id, "why": EVENT, "line": said}),
    )
}

// `a` in the history of `b`.
fn holds(f: &Fix, a: &str, b: &str) -> bool {
    git(f.cwd, &["merge-base", "--is-ancestor", a, b]).is_some()
}

fn tip(f: &Fix, name: &str) -> Result<String, String> {
    branches::tip(f.cwd, name)?.ok_or_else(|| format!("{name} names no commit"))
}

fn words(s: &str) -> Vec<String> {
    s.split([',', ' '])
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

// Step 1: the ask read, and refused where it is not one this command is for.
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it, EXPEDITE_BYPASSES_FULL_GATE.broken_check_alone_skipped
fn asked(f: &Fix, ask: &Ask) -> Result<Read, No> {
    let (batches, crates) = (words(&ask.batches), words(&ask.crates));
    let suites = words(&ask.suites);
    let change = ask.change.trim();
    let skip = Some(ask.skip.trim().to_owned()).filter(|s| !s.is_empty());
    let named = !(change.is_empty() || crates.is_empty() && suites.is_empty());
    if !named || !l7r_base::escape::enough(ask.reason.trim()) {
        return Err(No(2, USAGE.to_owned()));
    }
    let own = lines(f.common);
    let unbroken = |c: &String| stopped::not_broken(f, &own, &batches, c);
    let no = stopped::not_stopped(f, &own, &batches).or_else(|| skip.as_ref().and_then(unbroken));
    if let Some(why) = no {
        return Err(No(1, why));
    }
    let commit = format!("{change}^{{commit}}");
    let sha = git(f.cwd, &["rev-parse", "--verify", "-q", &commit])
        .ok_or_else(|| format!("{change} names no commit"))?
        .trim()
        .to_owned();
    if !holds(f, &sha, &tip(f, STAGING)?) {
        return Err(No(1, format!("{} is not on staging - hand it in first (make builder-done), then put its commit there on develop", short(&sha))));
    }
    if l7r_lane::lane_log::ejected(&sha, &log::read(f.common)) {
        return Err(No(
            1,
            format!(
                "{} was ejected, so staging holds its revert - name the commit of its repair",
                short(&sha)
            ),
        ));
    }
    let develop = tip(f, DEVELOP)?;
    let copied = l7r_gate_task_base::held::held_by(f.cwd, &develop, std::slice::from_ref(&sha));
    if holds(f, &sha, &develop) || !copied.is_empty() {
        return Err(No(
            1,
            format!("develop holds {} already - nothing to do", short(&sha)),
        ));
    }
    Ok(Read {
        sha,
        batches,
        crates,
        suites,
        skip,
    })
}

// The command's output file, empty: `l7r-lane/attempts/develop-fix-<sha>.log`.
fn attempt(common: &Path, sha: &str) -> Result<PathBuf, String> {
    let dir = common.join(log::DIR).join(crate::ask::ATTEMPTS);
    let file = dir.join(format!("{EVENT}-{}.log", short(sha)));
    at(
        &file,
        std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, "")),
    )?;
    Ok(file)
}

// Step 2: the scratch tree `aside` brought to `d` and the fix picked onto it: the commit it makes.
fn picked(aside: &Path, sha: &str, d: &str) -> Result<String, String> {
    // a pick that stopped leaves its conflict, and the checkout refuses over it
    let _ = git(aside, &["reset", "-q", "--hard"]);
    if git(aside, &["checkout", "-q", "--detach", d]).is_none() {
        return Err(format!(
            "{} could not be brought to {}",
            aside.display(),
            short(d)
        ));
    }
    if pick_copy(aside, sha)?.is_none() {
        return Err(format!("{} does not apply to develop ({}) without changes staging holds ahead of it - it goes to develop with them", short(sha), short(d)));
    }
    if git(aside, &["diff", "--quiet", d, "HEAD"]).is_some() {
        return Err(format!(
            "{} changes nothing on develop ({})",
            short(sha),
            short(d)
        ));
    }
    Ok(branches::tip(aside, "HEAD")?.unwrap_or_default())
}

// Steps 2 and 3: the fix picked and its tests green over `develop`'s code as it stands. Returns the tip they ran on and the pick.
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.develop_tests_first
fn tested(f: &Fix, read: &Read, aside: &Path, attempt: &Path) -> Result<(String, String), No> {
    let afresh = |c: &String| format!("rust-test CRATE={c} L7R_RUST_FRESH=1");
    let suite = |s: &String| format!("hooks-test SUITE={s}");
    let left = |c: &&String| REPORTED.contains(&c.as_str()) || read.skip.as_ref() == Some(*c);
    let own = f.checks.iter().filter(|c| !left(c));
    let targets: Vec<String> = read
        .crates
        .iter()
        .map(afresh)
        .chain(read.suites.iter().map(suite))
        .chain(own.cloned())
        .collect();
    for _ in 0..TRIES {
        let d = tip(f, DEVELOP)?;
        let c = picked(aside, &read.sha, &d)?;
        let exit = |t: &str| run_held(f.common, t, attempt, &|| (f.make)(aside, t, attempt));
        let red = targets.iter().find(|t| exit(t) != 0);
        if let Some(target) = red {
            return Err(No(
                1,
                format!(
                    "{} over develop ({}) is red in make {target} - nothing moved; its output: {}",
                    short(&read.sha),
                    short(&d),
                    attempt.display()
                ),
            ));
        }
        if fast_track::documents_alone(f.cwd, &d, &tip(f, DEVELOP)?)? {
            return Ok((d, c));
        }
    }
    Err(No(1, format!("develop took other code during each of {TRIES} runs of the tests - nothing moved; run it again")))
}

// Step 4: promotion's runner stopped, the move made, and the runner started again whatever came of it. Returns the move and what the
// start said.
fn paused(
    f: &Fix,
    read: &Read,
    aside: &Path,
    on: &(String, String),
) -> Result<(Moved, String), No> {
    let ran = (f.pause)()?;
    let moved = put(f, read, aside, on);
    let said = if ran {
        let started = (f.resume)();
        started.stdout + &started.stderr
    } else {
        "lane: promotion's runner was not running and is left so - make lane-start TIER=check starts it\n".to_owned()
    };
    match moved {
        Ok(moved) => Ok((moved, said)),
        Err(why) => Err(No(1, format!("{why}\n{}", said.trim_end()))),
    }
}

// The move alone: `develop` from its tip to the fix picked onto it, `staging` holding it first. `on`: the tip the tests ran on and the
// pick they ran.
fn put(f: &Fix, read: &Read, aside: &Path, on: &(String, String)) -> Result<Moved, String> {
    let sha = read.sha.as_str();
    for _ in 0..TRIES {
        let from = tip(f, DEVELOP)?;
        if !fast_track::documents_alone(f.cwd, &on.0, &from)? {
            return Err(format!(
                "develop took other code ({}) as promotion stopped - nothing moved; run it again",
                short(&from)
            ));
        }
        let to = if from == on.0 {
            on.1.clone()
        } else {
            picked(aside, sha, &from)?
        };
        if let Some(check) = &read.skip {
            skipped::owe(f.common, check, sha, (&from, &to))?;
        }
        if let (Swap::Moved, staging) = fast_track::put(f.cwd, &from, sha, &to)? {
            return Ok(Moved { from, to, staging });
        }
    }
    Err(format!(
        "the swap of develop was lost {TRIES} times running - run it again"
    ))
}

mod stopped;
#[cfg(test)]
pub(crate) mod tests;
