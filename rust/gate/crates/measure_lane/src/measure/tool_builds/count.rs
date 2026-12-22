// The builder trees' tool builds of a window and the slot wait before each (497 T17's `count.py`): every event-log `Phase` line of
// step `tool-build` whose tree is a builder's (`<...>/.worktrees/b<N>`), counted once across the logs by (tree, start, binary), its
// feature the log's name's leading number; its slot wait the same tree's `slot-wait` line ending 1.5 s before to 5 s after the build
// began, the nearest, each wait taken once.

use std::collections::{BTreeSet, HashSet};
use std::fmt::Write as _;

use l7r_check_rounds::checks::arbiter::epoch_iso;
use serde_json::Value;

// The paperwork commands 489 T65 serves from a kept build (`tool-source.sh`'s `tools_paperwork`); `tiers` and `help` run unbuilt
// (470 T83), so neither is a candidate (497 T17 left them out on both sides).
pub const PAPER: [&str; 7] = [
    "claims-triage",
    "decide",
    "plan-delta",
    "plan-verdict",
    "process-refs",
    "task-time",
    "task-withdraw",
];
// A wait may end this long before its build began...
// PROCESS: NONE (497 T17's pairing, a measurement's)
const WAIT_BEFORE: f64 = 1.5;
// ...or this long after.
// PROCESS: NONE (497 T17's pairing)
const WAIT_AFTER: f64 = 5.0;

// One tool build: its `t0` as written, its span in epoch seconds, its tree (`b<N>`) and clone path, the binary, the make that asked
// it, the feature and task it ran for, its exit code, the slot wait paired to it and why the launcher ran no kept build in its place
// (its line's `kept_why`, 499 T84; empty on a line written before it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Build {
    pub t0: String,
    pub a: f64,
    pub b: f64,
    pub tree: String,
    pub clone: String,
    pub name: String,
    pub make: String,
    pub feature: String,
    pub task: String,
    pub code: Option<i64>,
    pub wait: f64,
    pub kept_why: String,
}

impl Build {
    // How long it built.
    #[must_use]
    pub fn secs(&self) -> f64 {
        self.b - self.a
    }
}

// Row D's candidate: the gate, whole or one area's program (499 T38), built by a paperwork make.
#[must_use]
pub fn is_d(b: &Build) -> bool {
    (b.name == "l7r-gate" || b.name.starts_with("l7r-gate-")) && PAPER.contains(&b.make.as_str())
}

// Row E's candidate: every `l7r-rust` build.
#[must_use]
pub fn is_e(b: &Build) -> bool {
    b.name == "l7r-rust"
}

// The tree name of a builder's clone path (`b<N>` under a `.worktrees` directory), else none.
#[must_use]
pub fn builder_tree(clone: &str) -> Option<&str> {
    let (dir, name) = clone.rsplit_once('/')?;
    let n = name.strip_prefix('b')?;
    (dir.ends_with("/.worktrees") && !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
        .then_some(name)
}

// The feature an event log's file name begins with (`499-lane-....jsonl` is 499).
#[must_use]
pub fn feature_of(name: &str) -> String {
    name.split('-').next().unwrap_or_default().to_owned()
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

// A slot wait: its tree's clone path and its span.
struct Wait {
    clone: String,
    a: f64,
    b: f64,
}

// The window's builder-tree tool builds of the logs (each its feature and its text), oldest first, each with its slot wait. A wait is
// read where it ends within the window's reach (its own start may fall before the window).
#[must_use]
pub fn read(logs: &[(String, String)], (lo, hi): (f64, f64)) -> Vec<Build> {
    let (mut builds, mut waits, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    for (feature, body) in logs {
        let lines = body.lines().filter(|l| {
            l.contains("\"Phase\"") && (l.contains("tool-build") || l.contains("slot-wait"))
        });
        for line in lines {
            let Ok(r) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let (step, clone) = (text(&r, "step"), text(&r, "clone"));
            let Some(tree) = builder_tree(clone).filter(|_| r["ev"] == "Phase") else {
                continue;
            };
            let (a, b) = (epoch_iso(text(&r, "t0")), epoch_iso(text(&r, "t1")));
            let key = (
                step.to_owned(),
                clone.to_owned(),
                text(&r, "t0").to_owned(),
                text(&r, "name").to_owned(),
            );
            let wanted = match step {
                "slot-wait" => lo - WAIT_AFTER <= b && b < hi + WAIT_BEFORE,
                "tool-build" => lo <= a && a < hi,
                _ => false,
            };
            if !wanted || !seen.insert(key) {
                continue;
            }
            if step == "slot-wait" {
                waits.push(Wait {
                    clone: clone.to_owned(),
                    a,
                    b,
                });
            } else {
                builds.push(Build {
                    t0: text(&r, "t0").to_owned(),
                    a,
                    b,
                    tree: tree.to_owned(),
                    clone: clone.to_owned(),
                    name: text(&r, "name").to_owned(),
                    make: text(&r, "make").to_owned(),
                    feature: feature.clone(),
                    task: text(&r, "task").to_owned(),
                    code: r["code"].as_i64(),
                    wait: 0.0,
                    kept_why: text(&r, "kept_why").to_owned(),
                });
            }
        }
    }
    pair(&mut builds, &waits);
    builds
}

// Each build, oldest first, takes the nearest unused wait of its tree that ends in its reach.
fn pair(builds: &mut [Build], waits: &[Wait]) {
    builds.sort_by(|x, y| x.a.total_cmp(&y.a));
    let mut used = vec![false; waits.len()];
    for d in builds.iter_mut() {
        let gap = |w: &Wait| d.a - w.b;
        let best = waits
            .iter()
            .enumerate()
            .filter(|(i, w)| {
                !used[*i] && w.clone == d.clone && (-WAIT_BEFORE..=WAIT_AFTER).contains(&gap(w))
            })
            .min_by(|x, y| gap(x.1).abs().total_cmp(&gap(y.1).abs()));
        if let Some((i, w)) = best {
            used[i] = true;
            d.wait = w.b - w.a;
        }
    }
}

// One line of the table: its label, the builds, their seconds building and waiting.
fn row<'a>(out: &mut String, label: &str, rs: impl Iterator<Item = &'a Build>) {
    let (mut n, mut s, mut w) = (0, 0.0, 0.0);
    for r in rs {
        n += 1;
        s += r.secs();
        w += r.wait;
    }
    let _ = writeln!(
        out,
        "{label:<42} {n:>4} builds {s:>7.0} s building {w:>7.0} s slot wait"
    );
}

// A group of the table's builds: its row's label and which builds it holds.
type Group = (&'static str, fn(&Build) -> bool);

// The window's builds in all, by binary, row D's candidates by make and row E's by make.
#[must_use]
pub fn table(builds: &[Build]) -> String {
    let mut out = String::new();
    row(&mut out, "all", builds.iter());
    for name in builds
        .iter()
        .map(|b| b.name.as_str())
        .collect::<BTreeSet<_>>()
    {
        row(
            &mut out,
            &format!("binary {name}"),
            builds.iter().filter(|b| b.name == name),
        );
    }
    let make = |b: &Build| {
        if b.make.is_empty() {
            "(none)".to_owned()
        } else {
            b.make.clone()
        }
    };
    let groups: [Group; 2] = [
        ("D candidates: l7r-gate, a paperwork make", is_d),
        ("E candidates: l7r-rust", is_e),
    ];
    for (label, of) in groups {
        row(&mut out, label, builds.iter().filter(|b| of(b)));
        for m in builds
            .iter()
            .filter(|b| of(b))
            .map(make)
            .collect::<BTreeSet<_>>()
        {
            row(
                &mut out,
                &format!("  make {m}"),
                builds.iter().filter(|b| of(b) && make(b) == m),
            );
        }
    }
    out
}
