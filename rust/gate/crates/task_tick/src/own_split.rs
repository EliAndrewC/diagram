// `l7r-gate own-split <root> <events dir> <feature> <tasks>` - a bundle's own uncommitted files, for `make verify T=<task(s)>`'s review
// commit (`scripts/gates/review-tree.sh` step 2; 461 T36). It was the `split` of `scripts/land-alone.sh`'s Python, which the script read
// out of land-alone's text so the rule had one copy; 461 T30 retired that step, and the review tree's attribution reads the closing
// checks' claims ([`closing_split::claims`], 451 T311) instead - their one copy now.
//
// It prints a line a file: `own\t<path>` (a line filed under one of the tasks, in an event log of the feature, names it), `unnamed\t
// <path>` (no task's line names it: a make target's write, a generator's - the review tree redraws the maps itself, so it stays out
// unless `FILES=` names it) and `other\t<task>: <path> ...` (another task's alone). Exit 0, or 1 where git cannot be read.
//
// Where it does otherwise than land-alone's Python (461 T36, the builder's choices):
// - A file the bundle's lines name stays its own even where its edits were put back and only another task's change is left in it -
//   the Python's `putback` (451 T202) read each Edit's strings from the transcripts, a landing's need: a review commit that takes such a
//   file shows the reviewer another task's change, never drops the bundle's. In a pool tree no other task edits.
// - A SECTIONED file (`specs/<feature>/plan.md`, `tasks.md`, `plan-review.json`) is no one's: it holds every task's sections, and
//   land-alone staged its own by section. The review commit keeps HEAD's, as it did.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use l7r_records::features::archive::{plan_parts, tasks_parts};

use crate::closing_split::{claims, dirty_of, now, read_clone, World};
use crate::{reply, Reply};

const USAGE: &str = "usage: l7r-gate own-split <root> <events dir> <feature> <tasks>\n";
// The files land-alone staged by section, under the feature's `specs/` directory.
const SECTIONED: [&str; 3] = ["plan.md", "tasks.md", "plan-review.json"];

// The split's lines, as the module's head says, for the uncommitted files of `w` and the bundle `tasks` of `w.feature`.
#[must_use]
pub fn split(w: &World, tasks: &str) -> String {
    let tasks: BTreeSet<&str> = tasks
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .collect();
    let prefix = format!("{}-", w.feature);
    let ours = |stem: &str| stem == w.feature || stem.starts_with(&prefix);
    // the feature's directory, `F=461` or `F=461-landing-lane` alike
    let sectioned = |rel: &str| {
        // its feature's file, in either layout (498 T04)
        l7r_records::features::lookup::read(rel)
            .map(|r| (r.unit.name(), r.file))
            .is_some_and(|(dir, f)| {
                // a rolled-over part of the plan is sectioned as plan.md is (477 T329)
                let part = f.split_once('/').is_some_and(|(d, _)| d == plan_parts::DIR)
                    && plan_parts::is_part(rel)
                    // ...and of the open tasks as tasks.md is (477 T330)
                    || tasks_parts::is_part(rel);
                ours(dir) && (SECTIONED.contains(&f) || part)
            })
    };
    let (mut out, mut by) = (String::new(), BTreeMap::<&str, Vec<&str>>::new());
    let claims = claims(w);
    for (rel, cs) in &claims {
        if sectioned(rel) {
            continue;
        }
        if cs
            .iter()
            .any(|(f, t)| ours(f) && tasks.contains(t.as_str()))
        {
            let _ = writeln!(out, "own\t{rel}");
            continue;
        }
        for (_, t) in cs {
            let paths = by.entry(t).or_default();
            if paths.last() != Some(&rel.as_str()) {
                paths.push(rel);
            }
        }
    }
    for rel in w.dirty.iter().filter(|r| !claims.contains_key(*r)) {
        let _ = writeln!(out, "unnamed\t{rel}");
    }
    for (t, rels) in by {
        let _ = writeln!(out, "other\t{t}: {}", rels.join(" "));
    }
    out
}

// `l7r-gate own-split ...` (the module's head): the clone read and its split printed.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let [root, events, feature, tasks] = args else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let (status, log, events) = match read_clone(root, events, "own-split") {
        Ok(read) => read,
        Err(e) => return reply(String::new(), e, 1),
    };
    let world = World {
        root,
        common: Path::new(""),
        feature,
        exported: "",
        task: tasks,
        pool: Vec::new(),
        marks: Vec::new(),
        dirty: dirty_of(&status),
        log: &log,
        events,
        now: now(),
    };
    reply(split(&world, tasks), String::new(), 0)
}

#[cfg(test)]
mod tests;
