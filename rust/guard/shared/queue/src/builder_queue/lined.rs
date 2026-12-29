// A TASK LINE'S OWN WAITS, read in the set-down hook's forms - a `(waits: T<n> lands)`, `(waits: T<a>-T<b> land)` or `(waits: T<a>, T<b>
// land)` clause right after the id's bracketed tags ([`readings::landing`], the one reading), `after T<n>` in the line, and another open
// line's `lands before T<n>` - joined to a piece of work's `waits` ([`joined`]). Only a task with a box, open or ticked, is named (a
// line naming no box waits on nothing, as the set-down hook reads it), and never one of the piece's own tasks.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Entry, Facts};
use crate::builder_queue::readings;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A task the line comes after (the set-down hook's `AFTER`).
static AFTER: LazyLock<Regex> = LazyLock::new(|| re(r"\bafter ([ST]\d+[a-z]?)\b"));
// An open line saying it lands before another (the set-down hook's `BEFORE`).
static BEFORE: LazyLock<Regex> = LazyLock::new(|| re(r"\blands before ([ST]\d+[a-z]?)\b"));

// `entries` with each one's waits joined by the tasks its open tasks' lines wait on ([`named`]), in the order read, none twice.
pub(super) fn joined(entries: &[Entry], f: &Facts) -> Vec<Entry> {
    let boxed: BTreeSet<&String> = f.open.keys().chain(&f.ticked).collect();
    let before = lands_before(f);
    entries
        .iter()
        .map(|e| {
            let mut e = e.clone();
            for t in named(&e, f, &boxed, &before) {
                if !e.waits.contains(&t) {
                    e.waits.push(t);
                }
            }
            e
        })
        .collect()
}

// A task, to each open box whose line says it `lands before` it, in order: every open line read once for all the pieces asked.
fn lands_before(f: &Facts) -> BTreeMap<String, Vec<&String>> {
    let mut out: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    // the plain words are looked for first, for speed: a line without them cannot match the regex
    for (o, line) in f.open.iter().filter(|(_, l)| l.contains("lands before ")) {
        for c in BEFORE.captures_iter(line).map_while(Result::ok) {
            out.entry(c[1].to_owned()).or_default().push(o);
        }
    }
    out
}

// The tasks entry `e`'s open tasks' own lines wait on (the module's doc): each with a box, none of `e`'s own.
fn named(
    e: &Entry,
    f: &Facts,
    boxed: &BTreeSet<&String>,
    before: &BTreeMap<String, Vec<&String>>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (t, line) in e.tasks.iter().filter_map(|t| Some((t, f.open.get(t)?))) {
        if let Some((_, landed)) = readings::landing(line) {
            out.extend(
                boxed
                    .iter()
                    .filter(|b| landed(b.as_str()))
                    .map(|b| (*b).clone()),
            );
        }
        out.extend(
            AFTER
                .captures_iter(line)
                .map_while(Result::ok)
                .map(|c| c[1].to_owned()),
        );
        out.extend(before.get(t).into_iter().flatten().map(|o| (*o).clone()));
    }
    let mut seen = BTreeSet::new();
    out.retain(|t| boxed.contains(t) && !e.tasks.contains(t) && seen.insert(t.clone()));
    out
}
