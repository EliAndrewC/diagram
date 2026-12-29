// What an ident's triggers owe, that is, when a decision is due to be measured again:
// - a `date` trigger is due on its day;
// - a `landings` trigger is due once its count of tasks has landed on `develop` (`landed.rs`);
// - a `figure` trigger's make target is run and its figure compared with its limit, only where a reader is handed in (by
//   `make process-owed`, never by `make quick`, since running the target takes a run of its own);
// - an `event` trigger is named there too, and never due by any tool;
// - a `looks` trigger is listed there with its task, and its looks are taken by `make process-looks` (`looks.rs`).
//
// Once the decision is measured, a landings trigger counts the tasks in `<base>..develop`, where `base` is the commit that the last
// line of its ident's `measurements.jsonl` names. Counted by day, a decision measured again on its `since` day would still owe that
// day's earlier landings. Its `since` day is used only before the first measurement, or where this clone does not hold the base, which
// the owed line then says. A last line that names no base at all is refused (`unbased`), since it would leave the trigger owed.

use std::path::Path;

use serde_json::Value;

use super::landed::{args, landed};
use super::{looks, Figure};
use crate::checks::git_text;

// What opens the entry of a `looks` trigger among the events, by which it is printed apart from them.
pub(super) const LOOKS: &str = "looks: ";

// `git log` with `args`, as `git_text` reads it.
fn log(root: &Path, args: &[String]) -> String {
    git_text(root, &args.iter().map(String::as_str).collect::<Vec<_>>())
}

// `name`'s last measurement, the last written line of its `measurements.jsonl`: null where it does not parse, none where there is none.
fn last_measurement(root: &Path, name: &str) -> Option<Value> {
    let path = root.join(super::DIR).join(name).join("measurements.jsonl");
    let text = std::fs::read_to_string(path).ok()?;
    let line = text.lines().rev().find(|l| !l.trim().is_empty())?;
    Some(serde_json::from_str::<Value>(line).unwrap_or(Value::Null))
}

// The base a measurement names: in hex alone, so it is never read as an option of git's.
fn base(row: &Value) -> Option<&str> {
    let base = row.get("base").and_then(Value::as_str)?;
    (!base.is_empty() && base.chars().all(|c| c.is_ascii_hexdigit())).then_some(base)
}

// PROCESS: DECISION_REMEASURED_AT_TRIGGER.base_named_where_counted
// A last measurement that names no base, where a landings trigger counts from it: refused as it is recorded, for the count would
// go on from the trigger's `since` day and the measurement would clear nothing. Whether this clone holds the commit is not asked
// here, since the same record would then pass in one clone and be refused in another.
pub(super) fn unbased(root: &Path, name: &str, triggers: &[Value], problems: &mut Vec<String>) {
    if !triggers.iter().any(|t| words(t, "kind") == "landings") {
        return;
    }
    if last_measurement(root, name).is_some_and(|row| base(&row).is_none()) {
        problems.push(format!("{}/{name}/measurements.jsonl's last line names no base, so {name}'s landings trigger stays owed - add \"base\": \"<the commit of develop it was measured at, in hex>\" to it", super::DIR));
    }
}

// PROCESS: DECISION_REMEASURED_AT_TRIGGER.counted_from_last_measurement
// The tasks landed for `name`'s landings trigger, and where the count starts, in words: its last measurement's base, so measuring
// again clears the trigger on any day, or its `since` day where there is no measurement or no such commit here.
fn counted(main: &Main<'_>, name: &str, since: &str) -> (usize, String) {
    let Some(row) = last_measurement(main.root, name) else {
        return (landed_since(main, since), since.to_owned());
    };
    let held = base(&row).filter(|b| {
        let commit = format!("{b}^{{commit}}");
        !git_text(main.root, &["rev-parse", "--verify", "-q", &commit])
            .trim()
            .is_empty()
    });
    match held {
        Some(b) => (
            landed_after(main.root, b),
            format!("{b}, its last measurement's base"),
        ),
        None => (
            landed_since(main, since),
            format!("{since} (its last measurement names no base held here)"),
        ),
    }
}

// The tasks landed on `develop` (`karo_os::work_base`) since `base`: in its range, exact to the landing whatever the day.
fn landed_after(root: &Path, base: &str) -> usize {
    let range = format!("{base}..{}", karo_os::work_base::of(root));
    landed(&log(root, &args(&range, None)), None)
}

// The tree whose triggers a run reads, and the diff of `develop`'s task files. The diff is kept for the rest of the run, because
// each such `git log` takes more than a second: it starts at the day of the first landings trigger that asks for it, and is read
// again only for an earlier day. A trigger counted from its last measurement's base reads its own range instead, so it never draws
// the log back to its older `since` day.
pub(super) struct Main<'a> {
    pub root: &'a Path,
    log: std::cell::RefCell<Option<(String, String)>>,
}

impl<'a> Main<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Self {
            root,
            log: std::cell::RefCell::new(None),
        }
    }
}

// The tasks landed on `develop` since the start of `since` (none where there is neither it nor `origin/main`).
fn landed_since(main: &Main<'_>, since: &str) -> usize {
    let mut kept = main.log.borrow_mut();
    if kept.as_ref().is_none_or(|(from, _)| from.as_str() > since) {
        #[cfg(test)]
        super::asked("log");
        *kept = Some((
            since.to_owned(),
            log(
                main.root,
                &args(karo_os::work_base::of(main.root), Some(since)),
            ),
        ));
    }
    // each commit's own day, compared too: the log may run from an earlier trigger's day
    kept.as_ref()
        .map_or(0, |(_, text)| landed(text, Some(since)))
}

fn number(t: &Value, key: &str) -> Option<f64> {
    t.get(key).and_then(Value::as_f64)
}

fn words<'a>(t: &'a Value, key: &str) -> &'a str {
    t.get(key).and_then(Value::as_str).unwrap_or_default()
}

// A figure trigger read: the target's output, its pattern's first group, and the line it crosses.
fn figure(name: &str, t: &Value, read: Figure<'_>, owed: &mut Vec<String>) {
    let target = words(t, "target");
    let pattern = words(t, "figure");
    let found = read(target).and_then(|out| {
        let re = karo_text::regex::build(pattern).ok()?;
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

// PROCESS: DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed, DECISION_REMEASURED_AT_TRIGGER.owed_not_refused
// Each of `name`'s triggers read on `today`; `read` given, its figure and event triggers too.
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
            // A landings trigger is read only where no base is named, as in `make process-owed` and `make quick`. A run with a named
            // base (a filing, a hand-in, `make builder-checks`) judges one change: what the landings owe is no part of it and is not
            // printed, and that `git log -p` costs seconds of processor time.
            "landings" if karo_gate_core::delta_base::named(main.root).is_none() => {
                let since = words(t, "since");
                // a count of 0 or less is refused by `ident.rs`, and never due here
                let Some(count) =
                    number(t, "count").filter(|c| *c > 0.0 && super::ident::date_form(since))
                else {
                    continue;
                };
                let (n, from) = counted(main, name, since);
                #[allow(
                    clippy::cast_precision_loss,
                    reason = "a count of tasks, far below 2^52"
                )]
                if n as f64 >= count {
                    owed.push(format!(
                        "{name}: {n} task(s) landed on {} since {from}, its trigger {} - measure it again",
                        karo_os::work_base::word(karo_os::work_base::of(main.root)),
                        t.get("count").map_or(String::new(), Value::to_string)
                    ));
                }
            }
            "figure" => {
                if let Some(read) = read {
                    figure(name, t, read, owed);
                }
            }
            looks::KIND if read.is_some() => events.push(format!(
                "{LOOKS}{name}: {} ({}), taken by make process-looks as they come due",
                words(t, "task"),
                words(t, "rule")
            )),
            "event" if read.is_some() => {
                events.push(format!("{name}: its event trigger, {}", words(t, "case")));
            }
            _ => {}
        }
    }
}
