// A build half's hand-in never waits in silence.
//
// A build half's commit is kept off `staging` until its closing half hands in. A builder who was briefed for a build half but built
// the whole task expects no closing half, and nobody would know to brief one, so the commit would never reach `staging`. Three
// rules prevent it:
//
// 1. [`kind`]: a build half whose message says it completes its task, by a `Completes:` line or the words "no closing half", is
//    handed in as a fix, onto `staging`. It is not refused, because a refusal would send a fresh closing half to read again work
//    that is already done, while the tier review reads its Decisions list as it reads a fix's. A measurement keeps its kind: its
//    `Completes:` line has a rule of its own.
// 2. [`lane_line`]: any other build half is told that its commit is not on `staging` and waits on its closing half, with that
//    brief's command, which the ranking offers next: no session briefs it by hand, and the builder, whose tree is freed, cannot hand
//    in again.
// 3. [`off_staging`]: every `make builder-done` and `make builder-trees` lists the done refs whose commit neither `staging` nor
//    `origin/main` holds, with what each waits on. A build half's waits on its closing half. A lane fix-up's or repair's (its
//    `done` line has a `repair_of`, and a base that is not `staged`) waits on its batch, which carries it onto `staging` at its
//    end; a carry of it by hand would duplicate the lane's own. Where that batch has ended ([`ended`]), nothing will carry it, and
//    the `make repair-moot` that closes it is named. Any other is named as lost work where [`lost`] says so, with the carry that
//    puts it on `staging`, and is left out where a builder's tree is still held for its task or where it adds nothing but merges.
//    A commit on its task branch with no hand-in on record, its task still open on `staging`, is work kept for that task's next
//    handout, which builds on it ([`kept_for`]): it is named so, since the carry would put unreviewed work on `staging`.
//    Nothing is said where `staging` does not exist, since the lane then lands from the done refs themselves.
//
// A fix-up that the lane's end carried is a commit with a subject of its own there, so the rule for a carried commit (`held_by`)
// does not find it; `carried::copies` does.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::{dones, held_by, Done};

// The branch a staged hand-in moves: the land crate's `branches::STAGING`, which this crate cannot name because land builds on it.
const STAGING: &str = "refs/heads/staging";
// The kind a build half's brief names.
const BUILD_HALF: &str = "build-half";

// Whether MSG's `body` says the hand-in completes its task (rule 1).
fn whole(body: &str) -> bool {
    body.lines()
        .any(|l| l.trim_start().starts_with("Completes:"))
        || body.to_lowercase().contains("no closing half")
}

// The kind a hand-in is read as (rule 1): the brief's, but a build half claiming its whole task a fix.
#[must_use]
pub fn kind(kind: Option<String>, body: &str) -> Option<String> {
    match kind {
        Some(k) if k == BUILD_HALF && whole(body) => Some("fix".to_owned()),
        k => k,
    }
}

// The command that briefs the closing half of `feature`'s `tasks`.
fn closing(feature: &str, tasks: &str) -> String {
    format!("make builder-brief T={tasks} F={feature} KIND=closing-half")
}

// The command that briefs the closing half of the tasks the ref `refname` stands for in `all` (a task branch may stand for
// several). The first task's feature is the brief's; a task of another feature is named `<feature>:<task>`, as
// `l7r_base::names::own` reads it.
fn closing_of(all: &[Done], refname: &str) -> String {
    let split = |n: &str| {
        n.rsplit_once('-')
            .map_or((n.to_owned(), String::new()), |(f, t)| {
                (f.to_owned(), t.to_owned())
            })
    };
    let own: Vec<(String, String)> = all
        .iter()
        .filter(|d| d.refname == refname)
        .map(|d| split(&d.name))
        .collect();
    let lead = own.first().map_or(String::new(), |(f, _)| f.clone());
    let tasks: Vec<String> = own
        .iter()
        .map(|(f, t)| {
            if *f == lead {
                t.clone()
            } else {
                format!("{f}:{t}")
            }
        })
        .collect();
    closing(&lead, &tasks.join(","))
}

// What a hand-in is told of its commit's place (rule 2): a build half's (`base` `start`) that it waits off `staging`, any other
// that it is handed in to the lane. Then a line for each task of `also`, built in full by this hand-in, that `make builder-next`
// and the pool-idle Stop pass over.
#[must_use]
pub fn lane_line(base: Option<&str>, feature: &str, tasks: &[String], also: &[String]) -> String {
    if base == Some("start") {
        return format!("NOT on {STAGING}: a build half's commit waits on its closing half - {} - the ranking offers that brief next (make builder-next), so your report owes the session nothing for it\n", closing(feature, &tasks.join(",")));
    }
    let mut line = "handed in to the lane (make lane for its place)\n".to_owned();
    for t in also {
        let _ = writeln!(line, "builder-done: {feature} {t} built in full by this hand-in (ALSO=): its own done ref and the commit's `Built here: {t}` line pass it over, its box open until its tick");
    }
    line
}

// Each done commit's `done` lines on the pool's log under the git common directory `common`.
fn done_lines(common: Option<&Path>) -> Vec<Value> {
    common
        .map(|c| l7r_lane::lane_log::lines_of(&c.join(l7r_base::names::POOL_LOG)))
        .unwrap_or_default()
        .into_iter()
        .filter(|l: &Value| l["event"] == "done")
        .collect()
}

// The batch of the fix-up entry `id` under `common`, where the lane's log says that it has ended, landed or stopped
// (`lane_log::state_of`, which the land crate reads too). None for another kind of entry or for a batch still running.
fn ended(common: Option<&Path>, id: &str) -> Option<String> {
    use l7r_lane::lane_log::{lines_of, state_of, BatchState};
    use l7r_queue::builder_queue::repairs;
    let dir = l7r_base::names::lane_dir(common?);
    let entry = lines_of(&dir.join(repairs::FILE))
        .into_iter()
        .find(|e| e["kind"] == repairs::FIXUP && e["repair"] == id)?;
    let batch = entry["batch"].as_str()?.to_owned();
    let own: Vec<Value> = lines_of(&dir.join(l7r_base::names::LANE_LOG))
        .into_iter()
        .filter(|l| l["batch"] == batch.as_str())
        .collect();
    matches!(state_of(&own), BatchState::Landed | BatchState::Stopped).then_some(batch)
}

// Rule 3's list: the done refs whose commit `staging` and `origin/main` both lack, one line each, without those that [`lost`]
// leaves out. Empty where there are none, or where `staging` does not exist.
#[must_use]
pub fn off_staging(clone: &Path) -> String {
    let at = super::git(clone, &["rev-parse", "-q", "--verify", STAGING]).1;
    if at.trim().is_empty() {
        return String::new();
    }
    off_staging_of(clone, dones(clone))
}

// [`off_staging`] once `staging` is known to exist, from the reading of the done refs. A reading that failed is said, never taken
// for none.
pub fn off_staging_of(clone: &Path, read: Result<Vec<Done>, String>) -> String {
    let all = match read {
        Ok(d) => d,
        Err(why) => return format!("builder-done: {why}\n"),
    };
    let shas: Vec<String> = all.iter().map(|d| d.sha.clone()).collect();
    let mut held = held_by(clone, STAGING, &shas);
    held.extend(held_by(clone, "origin/main", &shas));
    // a fix-up that the lane's end carried under a subject of its own is held by that copy
    let rest: Vec<String> = shas
        .iter()
        .filter(|s| !held.contains(*s))
        .cloned()
        .collect();
    for rev in [STAGING, "refs/remotes/origin/main"] {
        held.extend(l7r_gate_task_base::carried::copies(clone, rev, &rest).into_keys());
    }
    // one line a ref: `dones` gives one `Done` for each task a task branch stands for
    let mut off: Vec<&Done> = Vec::new();
    for d in all.iter().filter(|d| !held.contains(&d.sha)) {
        if !off.iter().any(|o| o.refname == d.refname) {
            off.push(d);
        }
    }
    if off.is_empty() {
        return String::new();
    }
    let common = l7r_base::layout::common_dir(clone);
    let lines = done_lines(common.as_deref());
    let pool = common
        .as_deref()
        .map(l7r_base::builder_pool::read)
        .unwrap_or_default();
    let ahead = Ahead::of(clone, &off);
    let mut open = BTreeMap::new();
    let off_count = off.len();
    let mut shown = off_count;
    let mut out = head(off_count);
    for d in off {
        let last = lines.iter().rev().find(|l| l["commit"] == d.sha.as_str());
        let field = |k: &str| last.and_then(|l| l[k].as_str());
        let base = field("base");
        let short = d.sha.get(..10).unwrap_or(&d.sha);
        let name = &d.refname;
        let _ = if base == Some("start") {
            writeln!(
                out,
                "  {name} {short} (a build half) - waits on its closing half: {}",
                closing_of(&all, name)
            )
        } else if let Some(r) = field("repair_of").filter(|_| base != Some("staged")) {
            if let Some(batch) = ended(common.as_deref(), r) {
                writeln!(
                    out,
                    "  {name} {short} (the lane's repair {r}) - its batch {batch} has ended, so none carries it: close it with make repair-moot R={r} REASON=\"<why it is moot, two words or more>\""
                )
            } else {
                writeln!(
                out,
                "  {name} {short} (the lane's repair {r}) - waits on its batch, which carries it: make lane"
            )
            }
        } else if !lost(&ahead, &all, d, &pool) {
            shown -= 1;
            Ok(())
        } else if let Some(task) = last
            .is_none()
            .then(|| kept_for(clone, &all, d, &mut open))
            .flatten()
        {
            writeln!(out, "  {name} {short} - kept, not handed in: the next handout of {task}, still open, builds on it")
        } else {
            writeln!(out, "  {name} {short} - NEVER REACHED STAGING (lost work): make carry COMMIT={} in a tree at staging, then make file-staged", d.sha)
        };
    }
    if shown == 0 {
        return String::new();
    }
    out.replacen(&head(off_count), &head(shown), 1)
}

// The check's first line, for `n` refs.
fn head(n: usize) -> String {
    format!("builder-done: {n} done commit(s) {STAGING} does not hold:\n")
}

// The first task the ref `d` stands for (`all`'s under its name) whose box is open on `staging`, as `<feature> <task>`; none where
// each is ticked, or no tasks.md there holds one. An open box alone does not tell kept work from a lost hand-in, whose tick was lost
// with it, so the caller asks too that the pool's log holds no `done` line of the commit. `open` is each feature's open tasks as this run
// has read them, so a feature is read once for all its refs.
fn kept_for(
    clone: &Path,
    all: &[Done],
    d: &Done,
    open: &mut BTreeMap<String, String>,
) -> Option<String> {
    all.iter().filter(|o| o.refname == d.refname).find_map(|o| {
        let (f, t) = o.name.rsplit_once('-')?;
        let open = open
            .entry(f.to_owned())
            .or_insert_with(|| open_of(clone, f));
        open.lines()
            .any(|l| l.starts_with(&format!("- [ ] {t} ")))
            .then(|| format!("{f} {t}"))
    })
}

// The open tasks of the feature `f` as `staging` holds them; empty where it holds no such feature.
fn open_of(clone: &Path, f: &str) -> String {
    let Some(home) = l7r_gate_task_base::feature_path_at(clone, STAGING, f) else {
        return String::new();
    };
    let show = |rel: &str| {
        let (ok, text, _) = super::git(clone, &["show", &format!("{STAGING}:{home}/{rel}")]);
        ok.then_some(text)
    };
    l7r_records::features::task_view::open_tasks_at(&show, clone, STAGING, &home)
}

// Every commit that the refs asked of reach and neither `staging` nor `origin/main` does, each with its parents, by one question of git for
// all the refs; none where git could not answer.
pub(super) struct Ahead(Option<BTreeMap<String, Vec<String>>>);

impl Ahead {
    pub(super) fn of(clone: &Path, off: &[&Done]) -> Self {
        let mut args = vec!["rev-list", "--parents"];
        args.extend(off.iter().map(|d| d.sha.as_str()));
        args.push("--not");
        for rev in [STAGING, "refs/remotes/origin/main"] {
            if super::git(clone, &["rev-parse", "-q", "--verify", rev]).0 {
                args.push(rev);
            }
        }
        let (ok, list, _) = super::git(clone, &args);
        let commit = |line: &str| {
            let mut shas = line.split_whitespace().map(str::to_owned);
            Some((shas.next()?, shas.collect()))
        };
        Self(ok.then(|| list.lines().filter_map(commit).collect()))
    }

    // Whether `sha`'s history has a commit here that is no merge.
    pub(super) fn work(&self, sha: &str) -> bool {
        let Some(ahead) = &self.0 else {
            return true;
        };
        let (mut todo, mut seen) = (vec![sha], BTreeSet::new());
        while let Some(at) = todo.pop() {
            let Some(parents) = ahead.get(at).filter(|_| seen.insert(at)) else {
                continue;
            };
            if parents.len() < 2 {
                return true;
            }
            todo.extend(parents.iter().map(String::as_str));
        }
        false
    }
}

// Whether the commit of the ref `d` is lost work: no tree of `pool` is held for a task the ref stands for (`all`'s under its name),
// so no hand-in of it is still to come, and its history has a commit, merges aside, that neither `staging` nor `origin/main`
// reaches.
//
// A held tree can stand detached in the middle of its hand-in, so its branch may look abandoned when it is not. A merge is left out
// because the content of a merge that takes main in reaches `staging` through the hand-in. A git that cannot answer reads as lost,
// so that the notice is given and not dropped.
fn lost(ahead: &Ahead, all: &[Done], d: &Done, pool: &[l7r_base::builder_pool::Tree]) -> bool {
    let held = all.iter().filter(|o| o.refname == d.refname).any(|o| {
        let (f, t) = o.name.rsplit_once('-').unwrap_or_default();
        pool.iter().any(|h| {
            h.tasks
                .iter()
                .any(|x| *x == format!("{f}:{t}") || (h.feature == f && x == t))
        })
    });
    if held {
        return false;
    }
    ahead.work(&d.sha)
}
