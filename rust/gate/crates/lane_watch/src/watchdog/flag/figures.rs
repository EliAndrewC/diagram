// `make slow-run`: a figure for each question of `docs/process/question-lists/slow-run.md`, and the answer or the mark taken.

use std::path::Path;

use serde_json::Value;

use super::super::progress::{self, Tier};
use super::super::twice::{self, live, Build, Count};
use super::super::{lines, record, reply, stamp};
use super::{flags, line, Words, ANSWER};
use karo_gate_core::Reply;

// PROCESS: NONE - the runs before it that the fourth question shows
const BEFORE: usize = 5;
// PROCESS: NONE - the last answers the sixth question shows
const ANSWERS: usize = 3;
// How `make slow-run RUN=` hands the run on: the wrapper `scripts/gates/karo-gate.sh` sets a `RUN` of its own, so that name would reach
// here as the path of this program.
const RUN: &str = "SLOW_RUN";

// A run found in the rows: its name, its tier, its tree and pid, its builds, and when the first began and the last ended.
pub struct Run<'a> {
    pub named: twice::Named,
    pub key: (&'a str, u64),
    pub builds: Vec<&'a Build>,
    pub from: f64,
    pub to: f64,
}

// The runs of `builds`, oldest first, each named from the lane's `log`.
fn runs<'a>(common: &Path, log: &[Value], builds: &'a [Build]) -> Vec<Run<'a>> {
    let mut out: Vec<Run<'a>> = twice::runs(builds)
        .into_iter()
        .map(|(key, own)| {
            let from = own.iter().map(|b| b.from).fold(f64::INFINITY, f64::min);
            Run {
                named: live::name(common, log, key, from),
                key,
                from,
                to: own.iter().map(|b| b.to).fold(0.0, f64::max),
                builds: own,
            }
        })
        .collect();
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    out
}

// What one compile of each crate the run compiled should take, in minutes, at the usual seconds a crate.
#[must_use]
pub fn should(count: &Count, usual: f64) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a run's crates")]
    let n = count.crates as f64;
    n * usual / 60.0
}

// What the change of `tier`'s run `id` reaches, in words: the start line of `log` names the two commits it lies between.
#[must_use]
pub fn change(common: &Path, log: &[Value], tier: &Tier, id: &str) -> Option<String> {
    let start = log
        .iter()
        .find(|l| l["event"] == tier.start && l[tier.id] == id)?;
    let (from, to) = (start["develop"].as_str()?, start["snapshot"].as_str()?);
    let (krate, above, changed) = live::reach(common, from, to)?;
    Some(format!(
        "{changed} crate(s) changed, and {krate} reaches the most: {above} crate(s) are built on it"
    ))
}

// The answers to the questions, a line each, for `run` of `all`.
fn figures(common: &Path, env: &Env, all: &[Run], run: &Run, builds: &[Build]) -> Vec<String> {
    let c = twice::count(run.builds.iter().copied());
    let id = run.named.run.as_str();
    let min = |s: f64| s / 60.0;
    let should = twice::usual(builds, run.key).map_or_else(
        || "no other run of the last day to compare with".to_owned(),
        |u| {
            format!(
                "one compile of each of its {} crate(s) should take {:.1} min at the last day's usual {u:.1} s a crate",
                c.crates,
                should(&c, u)
            )
        },
    );
    let output = env.output(&run.named, run.key.0, run.from);
    let twice_said = if c.again == 0 {
        "no crate".to_owned()
    } else {
        let library = twice::library(output.as_deref().unwrap_or_default());
        format!(
            "{} crate(s), {:.1} min: {} - {}",
            c.again,
            min(c.again_s),
            c.named(),
            twice::said_library(library.as_deref())
        )
    };
    let change = run
        .named
        .tier
        .and_then(|t| change(common, &env.lane, &t, id))
        .unwrap_or_else(|| "not known for this run: git diff in its tree shows it".to_owned());
    // a check whose red was searched has several makes, its first the check itself
    let mut named = std::collections::BTreeSet::from([id]);
    let earlier: Vec<&Run> = all
        .iter()
        .filter(|r| r.key.0 == run.key.0 && r.from < run.from)
        .filter(|r| named.insert(&r.named.run))
        .collect();
    let mut before: Vec<String> = earlier
        .iter()
        .rev()
        .take(BEFORE)
        .map(|r| {
            let c = twice::count(r.builds.iter().copied());
            let (all, again) = (min(r.to - r.from), min(c.again_s));
            format!("{} {all:.0} min, {again:.1} of them twice", r.named.run)
        })
        .collect();
    if before.is_empty() {
        before.push("none in the last day".to_owned());
    }
    let s = progress::spent(output.as_deref().unwrap_or_default());
    let red = s
        .red
        .map_or_else(|| "no red".to_owned(), |r| format!("a red: {r}"));
    let answers: Vec<String> = env
        .watch
        .iter()
        .rev()
        .filter(|l| l["event"] == ANSWER)
        .take(ANSWERS)
        .map(|l| {
            let word = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
            let owed = if l["task"].is_null() {
                word("no_task")
            } else {
                word("task")
            };
            format!("{} {} ({owed})", word("flag"), word("cause"))
        })
        .collect();
    let answers = if answers.is_empty() {
        "none yet".to_owned()
    } else {
        answers.join("; ")
    };
    vec![
        format!(
            "slow-run: {id}, its builds from {} to {} - docs/process/question-lists/slow-run.md",
            stamp(run.from),
            stamp(run.to)
        ),
        format!(
            "1. What should it take, and what did it? {should}; its builds took {:.1} min in {:.1} min of the run",
            min(c.first_s + c.again_s),
            min(run.to - run.from)
        ),
        format!("2. Was anything compiled twice? {twice_said}"),
        format!("3. Which change made the rest compile, and how far does it reach? {change}"),
        format!("4. Have the last runs in this tree been so too? {}", before.join("; ")),
        format!(
            "5. Did it fail or wait in place of working? {red}; {} wait(s) for a compiler place, {:.1} min at least",
            s.waits,
            f64::from(u32::try_from(s.waited_s).unwrap_or(u32::MAX)) / 60.0
        ),
        format!("6. Which task mends it, or why is none owed? The last answers: {answers}"),
        format!(
            "Answer: make slow-run RUN={id} CAUSE=<compiled-twice|big-change|mixed|waited|failed|other> WHY=\"<what the figures show>\" \
             TASK=<id> or NO_TASK=\"<why none>\". Later: make slow-run RUN={id} MARK=<right|false-alarm|miss> WHY=\"<how it was seen>\""
        ),
    ]
}

// What the command reads beside the rows: the lane's log, the watchdog's, and the lane's attempts.
pub struct Env<'a> {
    pub common: &'a Path,
    pub lane: Vec<Value>,
    pub watch: Vec<Value>,
}

impl Env<'_> {
    fn output(&self, named: &twice::Named, clone: &str, start: f64) -> Option<String> {
        output(self.common, named, clone, start)
    }
}

// The output of a run: a tier's attempt log, or what a builder's check keeps in its tree.
#[must_use]
pub fn output(common: &Path, named: &twice::Named, clone: &str, start: f64) -> Option<String> {
    if named.tier.is_some() {
        let attempts = karo_text::names::lane_dir(common).join(crate::ask::ATTEMPTS);
        return progress::live::attempt(&attempts, &named.run).map(|(_, text)| text);
    }
    live::kept_output(Path::new(clone), start)
}

// `karo-gate lane watchdog slow-run` (`make slow-run`) at `now`, the event logs in `events`: the figures of RUN= or, with none named, of
// the run flagged last, else the last run of a tier; with CAUSE= its answer recorded, with MARK= its mark.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_run_answered`
#[must_use]
pub fn cli(common: &Path, events: &Path, env: &dyn Fn(&str) -> Option<String>, now: f64) -> Reply {
    let given = |k: &str| env(k).filter(|v| !v.trim().is_empty());
    let read = Env {
        common,
        lane: progress::live::lines(common),
        watch: lines(common),
    };
    let builds = live::builds(events, now - live::DAY_S);
    let all = runs(common, &read.lane, &builds);
    let last = || {
        let tiers = all.iter().rev().find(|r| r.named.tier.is_some());
        tiers.map(|r| r.named.run.clone())
    };
    let open = |f: &&super::Flag| f.answer.is_none();
    let raised = flags(&read.watch);
    let newest = || raised.iter().rev().find(open).or_else(|| raised.last());
    let id = given(RUN).or_else(|| newest().map(|f| f.run.clone()));
    let Some(id) = id.or_else(last) else {
        return reply(
            String::new(),
            "slow-run: no run in the last day\n".to_owned(),
            1,
        );
    };
    // a tier's run whose red was searched has several makes: its first is the run itself
    let run = all.iter().find(|r| r.named.run == id);
    let words = Words {
        cause: given("CAUSE"),
        why: given("WHY"),
        task: given("TASK"),
        no_task: given("NO_TASK"),
        mark: given("MARK"),
    };
    if words.cause.is_some() || words.mark.is_some() {
        let count = run.map_or_else(Count::default, |r| twice::count(r.builds.iter().copied()));
        let count = flagged(&read.watch, &id, count);
        return match line(&read.watch, &id, &words, &count, now) {
            Err(why) => reply(String::new(), format!("{why}\n"), 2),
            Ok(l) => match record(common, &l) {
                Ok(()) => reply(
                    format!(
                        "slow-run: {id} recorded - {}\n",
                        super::tally(&lines(common))
                    ),
                    String::new(),
                    0,
                ),
                Err(e) => reply(String::new(), format!("{e}\n"), 1),
            },
        };
    }
    match run {
        Some(r) => reply(
            figures(common, &read, &all, r, &builds).join("\n") + "\n",
            String::new(),
            0,
        ),
        None => reply(
            String::new(),
            format!("slow-run: no build of {id} in the last day's event logs\n"),
            1,
        ),
    }
}

// The count an answer is held to: the rows' own, or, where they are gone or cut short, what the flag's wake said.
fn flagged(watch: &[Value], id: &str, count: Count) -> Count {
    let said = watch
        .iter()
        .filter_map(|l| l["found"].as_array())
        .flatten()
        .filter(|f| f["evidence"]["flag"] == id)
        .filter_map(|f| {
            let e = &f["evidence"];
            Some((e["twice"].as_u64()?, e["twice_s"].as_f64()?))
        })
        .next_back();
    match said {
        Some((n, s)) if s > count.again_s => {
            let n = usize::try_from(n).unwrap_or(0);
            let mut c = count;
            (c.again, c.again_s) = (n, s);
            c.builds = vec![("its flag's count".to_owned(), n, s)];
            c
        }
        _ => count,
    }
}

#[cfg(test)]
pub(in crate::watchdog) mod tests;
