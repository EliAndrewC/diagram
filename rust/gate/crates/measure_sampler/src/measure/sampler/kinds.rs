// What each kind of tree uses, a sample's `kinds`: `code` (a Rust builder's), `light` (a documentation builder's) and `research` (a
// research session's pages tree), each tree by its directory's name with its memory and its processor time so far. So the settings of the
// places that compile nothing can say what they take from the compiled work (`docs/settings/sheets/`).
//
// The memory is [`super::pss`]'s. The processor time is what the tree's live processes have used, in their own work and in the children
// they have waited for, in hundredths of a second (Linux counts a process's time to user space in those). It grows from sample to sample
// while the tree is worked in; a process that ends unwaited takes its time with it, and a sum that fell is read as nothing used. A
// compile's own time is short of the truth, since sccache's server outside every tree waits for its compilers.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_text::builder_pool::{pages_nth, pages_role, Tree};
use l7r_text::layout::Layout;
use serde_json::{json, Map, Value};

use super::pss::Working;

pub const KEY: &str = "kinds";
// Each kind, as a sample names it and as the report does.
const EACH: [(&str, &str); 3] = [
    ("code", "compiled"),
    ("light", "documentation"),
    ("research", "research"),
];
// Hundredths of a second in one.
// PROCESS: NONE (a unit, no process decision)
const TICKS: f64 = 100.0;
// PROCESS: NONE (a unit, no process decision)
const GIB: f64 = 1_073_741_824.0;

// The pages trees beside the clone's others, whoever is in them.
#[must_use]
pub fn pages(common: &Path) -> Vec<PathBuf> {
    let first = Layout::from_common(common).role_tree(&pages_nth(1));
    first
        .parent()
        .and_then(|p| std::fs::read_dir(p).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| pages_role(p).is_some())
        .collect()
}

// The user and system time of the process in `dir`, its own and its waited-for children's, of its `stat`: the 12th to 15th fields past the
// name, which may itself hold spaces and brackets.
fn ticks(dir: &Path) -> u64 {
    let stat = std::fs::read_to_string(dir.join("stat")).unwrap_or_default();
    let rest = stat.rsplit_once(')').map_or("", |(_, rest)| rest);
    rest.split_whitespace()
        .skip(11)
        .take(4)
        .filter_map(|f| f.parse::<u64>().ok())
        .sum()
}

// The `kinds` of a sample: `work`, the processes found in `held` (the pool's) and then in `pages`, summed by tree. A pool tree that is one
// of the tools' own is left out.
#[must_use]
pub fn of(work: &[Working], held: &[&Tree], pages: &[PathBuf]) -> Value {
    let mut out: BTreeMap<&str, BTreeMap<String, (u64, u64)>> = BTreeMap::new();
    for w in work {
        let (kind, tree) = match held.get(w.at) {
            Some(t) if t.role() => continue,
            Some(t) => (if t.light() { "light" } else { "code" }, &t.tree),
            None => ("research", &pages[w.at - held.len()]),
        };
        let name = pages_role(tree).unwrap_or_else(|| {
            tree.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
        let sum = out.entry(kind).or_default().entry(name).or_default();
        sum.0 += w.bytes;
        sum.1 += ticks(&w.dir);
    }
    json!(out)
}

// What one kind used over a window.
#[derive(Default)]
struct Used {
    // The trees at each sample, and the GiB of them all; the GiB of each tree at each sample.
    trees: Vec<f64>,
    all: Vec<f64>,
    each: Vec<f64>,
    // Processor seconds between samples.
    secs: f64,
}

fn at_rank(values: &mut [f64], share: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a place in a list of samples"
    )]
    let at = (values.len().saturating_sub(1) as f64 * share).round() as usize;
    values.get(at).copied().unwrap_or(0.0)
}

fn used(rows: &[(f64, &Map<String, Value>)], kind: &str, gap: f64) -> Used {
    let mut out = Used::default();
    let of = |row: &Map<String, Value>| {
        row.get(KEY)
            .and_then(|k| k[kind].as_object().cloned())
            .unwrap_or_default()
    };
    let mut before: Option<(f64, Map<String, Value>)> = None;
    for (at, row) in rows.iter().filter(|(_, r)| r.contains_key(KEY)) {
        let now = of(row);
        let gib: Vec<f64> = now
            .values()
            .filter_map(|v| v[0].as_f64().map(|b| b / GIB))
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a count of trees")]
        out.trees.push(gib.len() as f64);
        out.all.push(gib.iter().fold(0.0, |sum, g| sum + g));
        out.each.extend(gib);
        if let Some((_, was)) = before.as_ref().filter(|(t, _)| at - t <= gap) {
            for (tree, v) in &now {
                let (is, was) = (v[1].as_f64(), was.get(tree).and_then(|w| w[1].as_f64()));
                out.secs += is.zip(was).map_or(0.0, |(i, w)| (i - w).max(0.0) / TICKS);
            }
        }
        before = Some((*at, now));
    }
    out
}

// The report's lines over `rows`, each a sample's time and fields, two samples more than `gap` seconds apart having nothing between them.
#[must_use]
pub fn lines(rows: &[(f64, &Map<String, Value>)], gap: f64) -> String {
    let mut spans = rows.iter().filter(|(_, r)| r.contains_key(KEY));
    let Some(first) = spans.next() else {
        return String::new();
    };
    let hours: f64 = spans
        .fold((first.0, 0.0), |(was, sum), (at, _)| {
            (
                *at,
                sum + Some(at - was).filter(|d| *d <= gap).unwrap_or(0.0),
            )
        })
        .1;
    let mut out = "  what each kind of tree uses (529 T10): trees worked in median / max | GiB a tree median / 90th | GiB of them all median / max | cores in use, all together\n".to_owned();
    for (kind, said) in EACH {
        let mut u = used(rows, kind, gap);
        let _ = writeln!(
            out,
            "    {said} | {:.0} / {:.0} | {:.2} / {:.2} | {:.2} / {:.2} | {:.2}",
            at_rank(&mut u.trees, 0.5),
            at_rank(&mut u.trees, 1.0),
            at_rank(&mut u.each, 0.5),
            at_rank(&mut u.each, 0.9),
            at_rank(&mut u.all, 0.5),
            at_rank(&mut u.all, 1.0),
            if hours > 0.0 { u.secs / hours } else { 0.0 }
        );
    }
    out + "    cores = processor seconds of the trees' own processes over the seconds sampled; compiled is short of the truth, the compilers sccache starts being waited for outside the trees\n"
}
