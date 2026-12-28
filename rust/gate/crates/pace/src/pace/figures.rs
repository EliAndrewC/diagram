// ONE TASK'S FIGURES, each what it took beyond what its change needed, so that a large task is not called slow: a crate that the change
// touched, or that stands on one it touched, had to be compiled, and so had one never compiled before from its text and the texts below it
// ([`Before`]); any other had not. The split is that of the compile hunt of 2026-12-26, which laid the night's minutes to two causes:
// libraries rebuilt because the base had moved, and guard crates compiled with optimization.
// What each figure is and where its limit comes from is in `.settings/pace.json`.
//
// A crate that the shared compiler cache served was not compiled: it is in no figure, and only its text is read, since what stands on it is
// due again when that is new.
//
// A task that changed no code and compiled nothing has only its turns.

use std::collections::{BTreeMap, BTreeSet};

use super::before::Before;
use super::crates::Crates;
use super::finished::Done;
use super::lines::{Line, Unit};
use super::minutes;
use super::small;
use super::usual::Usual;

// The seconds one crate took under one figure: in how many tasks, and cargo's own reasons.
#[derive(Debug, Default)]
pub struct Of {
    pub secs: f64,
    pub tasks: BTreeSet<String>,
    pub why: BTreeMap<String, usize>,
}

// Where the seconds past need went: by figure, by crate.
#[derive(Debug, Default)]
pub struct Spent(pub BTreeMap<&'static str, BTreeMap<String, Of>>);

impl Spent {
    // Adds `secs` of the compiled crate `u` to `figure`; `task` is whose they were, for promotion the run.
    pub fn add(&mut self, figure: &'static str, u: &Unit, secs: f64, task: &str) {
        let of = self.0.entry(figure).or_default();
        let of = of.entry(u.name.clone()).or_default();
        of.secs += secs;
        of.tasks.insert(task.to_owned());
        // `file /a/tree/src/x.rs` is a reason of its own for every tree
        let why = u.why.as_deref().unwrap_or("none");
        let why = why.split('/').next().unwrap_or_default().trim();
        *of.why.entry(why.to_owned()).or_default() += 1;
    }
}

pub const MOVED: &str = "moved-s";
pub const KNOWN: &str = "compiled-before-s";
// What `moved-s` leaves out as due: no limit holds it, and each look tells it, so that compiling made due by others' work cannot grow unseen.
pub const NEW_TEXT: &str = "others-new-text-s";
// Every crate compiled, needed or not, but those the shared cache served: it grows where an edit reaches a crate that many are built on.
pub const COMPILED: &str = "compiled-crates";
pub const OPTIMIZED: &str = "optimized-s";
pub const TWICE: &str = "same-text-again";
pub const IDLE: &str = "builds-without-an-edit";
pub const EACH: &str = "crate-times-usual";
pub const TOOLS: &str = "tools-not-its-own";
pub const REDS: &str = "red-runs";
pub const AFTER_RED: &str = "turns-after-a-red";
pub const WAIT: &str = "wait-s";
pub const TURNS: &str = "turns";
pub const PAPER: &str = "paper-turns";

// What a task's figures are read from.
pub struct Work<'a> {
    pub done: &'a Done,
    // the crates it changed
    pub own: &'a BTreeSet<String>,
    pub tree: &'a Crates,
    pub before: &'a Before<'a>,
    pub usual: &'a Usual<'a>,
    // the lines it is sized by, as `minutes::Lines` counts them
    pub size: usize,
    // the lines of checks and hand-ins that built nothing
    pub beside: &'a [Line],
}

// A crate and its text's hash.
type Has<'a> = (&'a str, Option<&'a str>);

// One run of `make` or `cargo`, which writes a line a crate: its process, or the line's own place where it has none.
type Run = (Option<u64>, usize);

fn run_of(l: &Line, place: usize) -> Run {
    (l.run, if l.run.is_some() { 0 } else { place })
}

impl Work<'_> {
    // Whether `l` is a line of this task: run in a tree of the pool, before its hand-in, in its feature's log.
    #[must_use]
    pub fn has(&self, l: &Line) -> bool {
        let task = l.task.as_deref().unwrap_or_default();
        let number = self.done.feature.split('-').next().unwrap_or_default();
        self.done.tasks.iter().any(|t| t == task) && l.log.starts_with(number) && l.in_pool()
    }

    // The figures, by name, from `lines`; what went past need is added to `spent`.
    #[must_use]
    pub fn figures(&self, lines: &[Line], spent: &mut Spent) -> BTreeMap<&'static str, f64> {
        let mine: Vec<&Line> = lines.iter().filter(|l| self.has(l)).collect();
        let mut of = BTreeMap::from([(TURNS, self.done.turns)]);
        if let Some((paper, red)) = self.done.of_builders {
            of.extend([(PAPER, paper), (AFTER_RED, red)]);
        }
        if let Some(clock) = &self.done.clock {
            of.extend(clock.figures(self.size));
        }
        let beside: Vec<&Line> = self.beside.iter().filter(|l| self.has(l)).collect();
        of.extend(minutes::of_lines(&mine, &beside));
        if mine.is_empty() {
            return of;
        }
        // a build is judged by the manifests its tree had then, not by those of the branch now
        let built = self.tree.as_built(mine.iter().copied());
        let then = Work {
            tree: built.as_ref().unwrap_or(self.tree),
            ..*self
        };
        then.compiled(&mine, &mut of, spent);
        if minutes::small(self.size) {
            of.extend(small::of(&mine, then.tree, self.own));
        }
        let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        let red = |l: &Line| (l.is("build") || l.is("test")) && l.code != Some(0);
        let reds = mine.iter().enumerate().filter(|(_, l)| red(l));
        let reds: BTreeSet<Run> = reds.map(|(n, l)| run_of(l, n)).collect();
        of.insert(REDS, count(reds.len()));
        let waits = mine.iter().filter(|l| l.is("slot-wait"));
        of.insert(WAIT, waits.map(|l| l.took()).sum());
        let tools = mine.iter().filter(|l| then.needless_tool(l));
        of.insert(TOOLS, count(tools.count()));
        of
    }

    // Whether `l` built a tool again though nothing the task changed is in it. A call that found it as it should be compiled nothing.
    // PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
    fn needless_tool(&self, l: &Line) -> bool {
        // what is in a tool is the crates below it too: one built again because a crate it stands on is the task's was due,
        // but for a shared library, which the launcher has a kept build serve, and marks a build made all the same
        let due = |c: &str| self.own.contains(c) || self.tree.stands_on(c, false, self.own);
        // a program's own name has dashes where its crate has none, or another name than its crate, which its unit tells
        let mut made = l.rebuilt.iter().map(|c| c.replace('-', "_"));
        let its = made.any(|c| due(&c)) || l.units().any(|(u, _)| due(&u.name));
        // the line's own reason names a file, which tells it where no crate it lists does
        let edited = |f: &str| !self.own.is_disjoint(&self.tree.changed(&[f.to_owned()]));
        let its = its || l.newer().is_some_and(edited);
        l.is("tool-build") && !l.rebuilt.is_empty() && (l.unchanged() || !its)
    }

    // The figures of what `mine` compiled.
    fn compiled(&self, mine: &[&Line], of: &mut BTreeMap<&'static str, f64>, spent: &mut Spent) {
        let task = self.done.name();
        // the seconds of the crates whose usual time is known, and those that they usually take
        let (mut took, mut usual) = (0.0, 0.0);
        // each crate of one kind, profile and features as it was last compiled: its text, and those that the crates below it had by then
        let mut had = BTreeMap::new();
        let mut last: BTreeMap<&str, Option<&str>> = BTreeMap::new();
        // the runs that compiled something, the first one first, and whether a crate of the task's had a new text in it
        let mut runs: Vec<(Run, bool)> = Vec::new();
        for k in [MOVED, NEW_TEXT, COMPILED, KNOWN, OPTIMIZED, TWICE] {
            of.insert(k, 0.0);
        }
        // an edit seen in a line that compiled nothing is the next one's
        let mut edited = false;
        for (n, l) in mine.iter().enumerate().filter(|(_, l)| l.is("build")) {
            // a line's crates stand in the order they were done, which need not be that of who stands on whom
            for (u, _) in l.units() {
                let old = last.insert(&u.name, u.content());
                edited |= self.own.contains(&u.name) && old != Some(u.content());
            }
            for (u, secs) in l.compiled() {
                *of.entry(COMPILED).or_default() += 1.0;
                let name = u.name.as_str();
                if let Some(usually) = self.usual.secs(u, |l| self.has(l)) {
                    took += secs;
                    usual += usually;
                    if secs > usually {
                        spent.add(EACH, u, secs - usually, &task);
                    }
                }
                let mut past = |figure: &'static str, by: f64| {
                    *of.entry(figure).or_default() += by;
                    spent.add(figure, u, secs, &task);
                };
                if !["", "opt 0"].contains(&u.profile.as_str()) {
                    past(OPTIMIZED, secs);
                }
                let own = self.own.contains(name);
                if !own && self.tree.ours(name) && !self.tree.stands_on(name, u.tests(), self.own) {
                    let earlier: Vec<&Unit> = self.before.earlier(l, u).collect();
                    past(if earlier.is_empty() { NEW_TEXT } else { MOVED }, secs);
                    if earlier.iter().any(|e| e.built() == u.built()) {
                        past(KNOWN, secs);
                    }
                }
                if own {
                    let below = self.tree.below(name, u.tests());
                    let below = last.iter().filter(|(c, _)| below.contains(*c));
                    let below: Vec<Has<'_>> = below.map(|(c, t)| (*c, *t)).collect();
                    let (name, kind, profile, features, text) = u.built();
                    let now = (text, below);
                    if had.insert((name, kind, profile, features), now.clone()) == Some(now) {
                        past(TWICE, 1.0);
                    }
                }
            }
            if l.compiled().next().is_none() {
                continue;
            }
            let run = run_of(l, n);
            let edited = std::mem::take(&mut edited);
            if let Some((_, e)) = runs.iter_mut().find(|(r, _)| *r == run) {
                *e |= edited;
            } else {
                runs.push((run, edited));
            }
        }
        let idle = runs.iter().skip(1).filter(|(_, edited)| !edited);
        of.insert(IDLE, idle.map(|_| 1.0).sum());
        if usual > 0.0 {
            of.insert(EACH, took / usual);
        }
    }
}
