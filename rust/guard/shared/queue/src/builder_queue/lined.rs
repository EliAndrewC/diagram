// A TASK LINE'S OWN WAITS (477 T526): a queue line's `waits=` adds to what its tasks' own `tasks.md` lines wait on, never replaces
// it. Found 2026-12-14: `make queue-add F=486 T=T17 WAITS=T22` wrote a line whose `waits=T22` alone was read, T17's own `(waits:
// T01-T16 land)` dropped, and the runner dispatched 486 T17, the feature's closing audit, before T05-T16 landed: an unlisted task
// was held by its line (the set-down hook's reading, `waits_on`), a queued one by its queue line alone.
//
// The tasks a line names are read in the set-down hook's forms - a `(waits: T<n> lands)`, `(waits: T<a>-T<b> land)` or `(waits: T<a>,
// T<b> land)` clause right after the id's bracketed tags (its `landing`, the one reading), `after T<n>` in the line, and another open line's `lands before
// T<n>` - and join the entry's `waits=` as if written there ([`joined`]), so the queue's own rules judge them (ticked, promoted,
// carried, on `develop` or `staging`) as they judge the rest. Only a task with a box, open or ticked, is named (a line naming no box
// waits on nothing, as the set-down hook reads it), and never one of the entry's own tasks (a bundle goes to one builder). A `(waits:
// a full day after ...)` clause holds its entry besides until a day past its tasks' latest landing ([`days`], the hook's own
// `day_after_waits`). A GM question is no line's wait here: the queue's is `waits=GM`.
// GUARD_EDIT_OK: feature 477 T526 - a queue line's waits add to its task line's own

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Entry, Facts};
use crate::guards::set_down_hooks;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A task the line comes after (the set-down hook's `AFTER`).
static AFTER: LazyLock<Regex> = LazyLock::new(|| re(r"\bafter (T\d+[a-z]?)\b"));
// An open line saying it lands before another (the set-down hook's `BEFORE`).
static BEFORE: LazyLock<Regex> = LazyLock::new(|| re(r"\blands before (T\d+[a-z]?)\b"));

// `entries` with each one's `waits=` joined by the tasks its open tasks' lines wait on ([`named`]), in the order read, none twice.
pub(super) fn joined(entries: &[Entry], f: &Facts) -> Vec<Entry> {
    entries
        .iter()
        .map(|e| {
            let mut e = e.clone();
            for t in named(&e, f) {
                if !e.waits.contains(&t) {
                    e.waits.push(t);
                }
            }
            e
        })
        .collect()
}

// The tasks entry `e`'s open tasks' own lines wait on (the module's doc): each with a box, none of `e`'s own.
fn named(e: &Entry, f: &Facts) -> Vec<String> {
    let boxed: BTreeSet<&String> = f.open.keys().chain(&f.ticked).collect();
    let mut out: Vec<String> = Vec::new();
    for (t, line) in e.tasks.iter().filter_map(|t| Some((t, f.open.get(t)?))) {
        if let Some((_, landed)) = set_down_hooks::landing(line) {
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
        out.extend(
            f.open
                .iter()
                .filter(|&(_, l)| {
                    BEFORE
                        .captures_iter(l)
                        .map_while(Result::ok)
                        .any(|c| &c[1] == t)
                })
                .map(|(o, _)| o.clone()),
        );
    }
    let mut seen = BTreeSet::new();
    out.retain(|t| boxed.contains(t) && !e.tasks.contains(t) && seen.insert(t.clone()));
    out
}

// Each entry whose open task's line holds a day-after clause still within its day, by the entry's line: `<task>'s own line (waits:
// <when>)`. A log that cannot be read holds nothing, as the scheduling policy's reading does: a pick the session sees, never one hidden.
pub(super) fn days(
    clone: &Path,
    dir: &Path,
    f: &Facts,
    entries: &[Entry],
) -> BTreeMap<usize, Vec<String>> {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut lands = set_down_hooks::Lands::new();
    let mut out = BTreeMap::new();
    for e in entries {
        let held: Vec<String> = e
            .tasks
            .iter()
            .filter_map(|t| Some((t, f.open.get(t)?)))
            .filter(|(_, line)| {
                set_down_hooks::day_after_waits(clone, &name, line, &mut lands).unwrap_or(false)
            })
            .map(|(t, line)| {
                let when = line.split_once("(waits: ").map_or("", |(_, w)| w);
                format!(
                    "{t}'s own line (waits: {}",
                    when.split_inclusive(')').next().unwrap_or("")
                )
            })
            .collect();
        if !held.is_empty() {
            out.insert(e.line, held);
        }
    }
    out
}

// Entry `e`'s day-after holds ([`days`], filled by [`super::board_in`]).
pub(super) fn day_waits(e: &Entry, f: &Facts) -> Vec<String> {
    f.days.get(&e.line).cloned().unwrap_or_default()
}
