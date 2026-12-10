//! What an ident's triggers owe (plan D12): a `date` trigger due on its day; a `landings` trigger due once its count of tasks has
//! landed on `origin/main` since its date; a `figure` trigger's make target run and its figure read against its line, only where a
//! reader is handed in (`make process-owed`, never `make quick`, a run costing a run of its own); an `event` trigger named there,
//! never due by any tool.
//!
//! THE LANDINGS READER (D12: "counted from main's history by a reader T05's builder names and pins"): the landing's tick commits on
//! `origin/main`, whose subject `land`'s `ticks.rs` writes as `<feature>: T.. T.. ticked (make land)` - the one record of main's
//! landed tasks every landing writes, one commit a feature a landing. Each `(feature, task)` counts once; a tick by another road
//! (the lane's owed tick, `<feature> T<n> ticked (the lane, ...)`, the direct route's, a tick by hand) is not counted, a GUESS
//! that it is rare now (8 lane and direct-route ticks and 11 by hand against 123 by `make land` on main since 2026-12-04, read
//! 2026-12-07; `docs/process/process-idents.md` gives the command and the wider window).
//! Pinned by `landings_are_counted_from_main_s_tick_commits`. Once measured, a landings trigger counts the ticks in
//! `<base>..origin/main`, `base` its ident's last `measurements.jsonl` line's, exact to the landing (479 T40: counted by day, a
//! re-measure on its `since` day left that day's earlier landings owed); its `since` day only before the first measurement, or
//! where that base is not in the clone. Pinned by `a_landings_trigger_counts_from_its_last_measurement_s_base`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::Figure;
use crate::checks::git_text;

/// A landing's tick subject, as `land`'s `ticks.rs` writes it (`task`'s `closing_split.rs` reads the same form).
static LANDED: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"^(\S+): ((?:T\d+ )+)ticked \(make land\)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

/// The tasks the tick subjects in `subjects` (one a line) landed, each `(feature, task)` once.
#[must_use]
pub fn landed(subjects: &str) -> usize {
    let mut tasks = BTreeSet::new();
    for line in subjects.lines() {
        if let Ok(Some(c)) = LANDED.captures(line) {
            let feature = c.get(1).map_or("", |m| m.as_str());
            for task in c.get(2).map_or("", |m| m.as_str()).split_whitespace() {
                tasks.insert((feature.to_owned(), task.to_owned()));
            }
        }
    }
    tasks.len()
}

/// The base commit of `name`'s last `measurements.jsonl` line, where it names one in hex that this clone holds.
fn last_base(root: &Path, name: &str) -> Option<String> {
    let path = root.join(super::DIR).join(name).join("measurements.jsonl");
    let text = std::fs::read_to_string(path).ok()?;
    let line = text.lines().rev().find(|l| !l.trim().is_empty())?;
    let row = serde_json::from_str::<Value>(line).ok()?;
    let base = row.get("base").and_then(Value::as_str)?;
    // in hex alone, so it is never read as an option of git's
    let hex = !base.is_empty() && base.chars().all(|c| c.is_ascii_hexdigit());
    let held = hex
        && !git_text(
            root,
            &["rev-parse", "--verify", "-q", &format!("{base}^{{commit}}")],
        )
        .trim()
        .is_empty();
    held.then(|| base.to_owned())
}

/// The tasks landed on `origin/main` since `base`: in its range, exact to the landing whatever the day.
fn landed_after(root: &Path, base: &str) -> usize {
    landed(&git_text(
        root,
        &["log", &format!("{base}..origin/main"), "--format=%s"],
    ))
}

/// The tree a run reads the triggers in, and `origin/main`'s log, read at the first landings trigger that asks it and kept for the rest
/// of the run (477 T363: a `git log` of main whole per trigger, 1.5 to 1.9 s each at load 35 on 22 cores, 2026-12-10).
pub(super) struct Main<'a> {
    pub root: &'a Path,
    log: std::cell::OnceCell<String>,
}

impl<'a> Main<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Self {
            root,
            log: std::cell::OnceCell::new(),
        }
    }
}

/// The tasks landed on `origin/main` since the start of `since` (none where there is no `origin/main`).
fn landed_since(main: &Main<'_>, since: &str) -> usize {
    // each commit's own day, compared here: git's `--since` reads a year past 2100 as no date and lists everything
    let log = main.log.get_or_init(|| {
        #[cfg(test)]
        super::asked("log");
        git_text(main.root, &["log", "origin/main", "--format=%cs %s"])
    });
    let subjects: Vec<&str> = log
        .lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(day, _)| *day >= since)
        .map(|(_, subject)| subject)
        .collect();
    landed(&subjects.join("\n"))
}

fn number(t: &Value, key: &str) -> Option<f64> {
    t.get(key).and_then(Value::as_f64)
}

fn words<'a>(t: &'a Value, key: &str) -> &'a str {
    t.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// A figure trigger read: the target's output, its pattern's first group, and the line it crosses.
fn figure(name: &str, t: &Value, read: Figure<'_>, owed: &mut Vec<String>) {
    let target = words(t, "target");
    let pattern = words(t, "figure");
    let found = read(target).and_then(|out| {
        let re = l7r_shared::regex::build(pattern).ok()?;
        let caps = re.captures(&out).ok().flatten()?;
        caps.get(1)?.as_str().trim().parse::<f64>().ok()
    });
    let Some(x) = found else {
        owed.push(format!("{name}: make {target} printed no figure matching {pattern} - run it by hand and read the figure"));
        return;
    };
    for (side, crossed) in [("above", true), ("below", false)] {
        if let Some(line) = number(t, side) {
            if (crossed && x > line) || (!crossed && x < line) {
                owed.push(format!(
                    "{name}: make {target}'s figure {x} is {side} {} - measure it again",
                    t.get(side).map_or(String::new(), Value::to_string)
                ));
            }
        }
    }
}

/// Each of `name`'s triggers read on `today`; `read` given, its figure and event triggers too.
pub(super) fn due(
    main: &Main<'_>,
    name: &str,
    triggers: &[Value],
    today: &str,
    read: Option<Figure<'_>>,
    owed: &mut Vec<String>,
    events: &mut Vec<String>,
) {
    for t in triggers {
        match words(t, "kind") {
            "date" if super::ident::date_form(words(t, "due")) && words(t, "due") <= today => {
                owed.push(format!(
                    "{name}: its date trigger fell due on {} - measure it again",
                    words(t, "due")
                ));
            }
            "landings" => {
                let since = words(t, "since");
                // a count of 0 or less is refused by `ident.rs`, and never due here
                let Some(count) =
                    number(t, "count").filter(|c| *c > 0.0 && super::ident::date_form(since))
                else {
                    continue;
                };
                // 479 T40: counted from the last measurement's base where there is one, so a re-measure clears the trigger on
                // any day; by day from `since` only before the first measurement, or where its base is not in this clone
                let (n, from) = match last_base(main.root, name) {
                    Some(base) => (
                        landed_after(main.root, &base),
                        format!("{base}, its last measurement's base"),
                    ),
                    None => (landed_since(main, since), since.to_owned()),
                };
                #[allow(
                    clippy::cast_precision_loss,
                    reason = "a count of tasks, far below 2^52"
                )]
                if n as f64 >= count {
                    owed.push(format!(
                        "{name}: {n} task(s) landed on origin/main since {from}, its trigger {} - measure it again",
                        t.get("count").map_or(String::new(), Value::to_string)
                    ));
                }
            }
            "figure" => {
                if let Some(read) = read {
                    figure(name, t, read, owed);
                }
            }
            "event" if read.is_some() => {
                events.push(format!("{name}: its event trigger, {}", words(t, "case")));
            }
            _ => {}
        }
    }
}
