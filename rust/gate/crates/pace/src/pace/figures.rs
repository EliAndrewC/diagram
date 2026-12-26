// ONE TASK'S FIGURES, each what it took beyond what its change needed, so that a large task is not called slow: a crate that the change
// touched, or that stands on one it touched, had to be compiled, and any other had not. The split is that of the compile hunt of 2026-12-26,
// which laid the night's minutes to two causes: libraries rebuilt because the base had moved, and guard crates compiled with optimization.
// What each figure is and where its limit comes from is in `docs/settings/pace.json`.
//
// A task that changed no code and compiled nothing has only its turns.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use super::crates::Crates;
use super::finished::Done;
use super::lines::Line;

// A crate as it was compiled: the crate, its kind, its profile, its features and its text.
type Built = [String; 5];

fn built(u: &Value) -> Built {
    ["crate", "kind", "profile", "features", "content"].map(|k| u[k].to_string())
}

// When each crate, as it was compiled, was first done, in any tree and by anyone.
#[must_use]
pub fn first_seen(lines: &[Line]) -> HashMap<Built, f64> {
    let mut seen = HashMap::new();
    for l in lines.iter().filter(|l| l.is("build")) {
        for (u, _) in l.units() {
            let at = seen.entry(built(u)).or_insert(l.to);
            *at = l.to.min(*at);
        }
    }
    seen
}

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
    pub fn add(&mut self, figure: &'static str, u: &Value, secs: f64, task: &str) {
        let name = u["crate"].as_str().unwrap_or_default().to_owned();
        let of = self.0.entry(figure).or_default().entry(name).or_default();
        of.secs += secs;
        of.tasks.insert(task.to_owned());
        // `file /a/tree/src/x.rs` is a reason of its own for every tree
        let why = u["why"].as_str().unwrap_or("none");
        let why = why.split('/').next().unwrap_or_default().trim();
        *of.why.entry(why.to_owned()).or_default() += 1;
    }
}

pub const MOVED: &str = "moved-s";
pub const KNOWN: &str = "compiled-before-s";
pub const OPTIMIZED: &str = "optimized-s";
pub const TWICE: &str = "same-text-again";
pub const IDLE: &str = "builds-without-an-edit";
pub const EACH: &str = "crate-s";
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
    pub seen: &'a HashMap<Built, f64>,
}

impl Work<'_> {
    // Whether `l` is a line of this task: run in a tree of the pool, before its hand-in, in its feature's log.
    fn has(&self, l: &Line) -> bool {
        let task = l.v["task"].as_str().unwrap_or_default();
        let number = self.done.feature.split('-').next().unwrap_or_default();
        self.done.tasks.iter().any(|t| t == task) && l.log.starts_with(number) && l.in_pool()
    }

    // The figures, by name, from `lines`; what went past need is added to `spent`.
    #[must_use]
    pub fn figures(&self, lines: &[Line], spent: &mut Spent) -> BTreeMap<&'static str, f64> {
        let mine: Vec<&Line> = lines.iter().filter(|l| self.has(l)).collect();
        let mut of = BTreeMap::from([
            (TURNS, self.done.turns),
            (PAPER, self.done.paper),
            (AFTER_RED, self.done.red),
        ]);
        if mine.is_empty() {
            return of;
        }
        self.compiled(&mine, &mut of, spent);
        let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        let red = |l: &&&Line| (l.is("build") || l.is("test")) && l.v["code"] != 0;
        of.insert(REDS, count(mine.iter().filter(red).count()));
        let waits = mine.iter().filter(|l| l.is("slot-wait"));
        of.insert(WAIT, waits.map(|l| l.took()).sum());
        let tools = mine.iter().filter(|l| self.needless_tool(l));
        of.insert(TOOLS, count(tools.count()));
        of
    }

    // Whether `l` built a tool again though nothing the task changed is in it.
    fn needless_tool(&self, l: &Line) -> bool {
        let made = l.v["rebuilt"].as_array().into_iter().flatten();
        // a program's own name has dashes where its crate has none
        let mut made = made.filter_map(|c| c.as_str().map(|c| c.replace('-', "_")));
        l.is("tool-build") && !made.any(|c| self.own.contains(&c))
    }

    // The figures of what `mine` compiled.
    fn compiled(&self, mine: &[&Line], of: &mut BTreeMap<&'static str, f64>, spent: &mut Spent) {
        let task = self.done.name();
        let (mut all, mut crates) = (0.0, 0.0);
        let mut had: BTreeSet<Built> = BTreeSet::new();
        let mut texts: BTreeSet<(String, String)> = BTreeSet::new();
        for k in [MOVED, KNOWN, OPTIMIZED, TWICE, IDLE] {
            of.insert(k, 0.0);
        }
        for l in mine.iter().filter(|l| l.is("build")) {
            let (first, mut edited, mut any) = (had.is_empty(), false, false);
            for (u, secs) in l.units() {
                let name = u["crate"].as_str().unwrap_or_default();
                let mut past = |figure: &'static str, by: f64| {
                    *of.entry(figure).or_default() += by;
                    spent.add(figure, u, secs, &task);
                };
                any = true;
                all += secs;
                crates += 1.0;
                if u["profile"].as_str().is_some_and(|p| p != "opt 0") {
                    past(OPTIMIZED, secs);
                }
                let own = self.own.contains(name);
                if own {
                    edited |= texts.insert((name.to_owned(), u["content"].to_string()));
                } else if self.tree.ours(name) && !self.tree.stands_on(name, self.own) {
                    past(MOVED, secs);
                    if self.seen.get(&built(u)).is_some_and(|t| *t < l.from) {
                        past(KNOWN, secs);
                    }
                }
                if !had.insert(built(u)) && own {
                    past(TWICE, 1.0);
                }
            }
            if any && !first && !edited {
                *of.entry(IDLE).or_default() += 1.0;
            }
        }
        if crates > 0.0 {
            of.insert(EACH, all / crates);
        }
    }
}
