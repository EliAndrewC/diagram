// `make audit`'s count of the plan gate's escapes (`PLAN_REVIEW_OK`) by what the gate held. It is read from each record's `held`
// list, the `{feature, rule, blocks}` rows the plan gate writes where it honors the escape (`bypass_record`, the plan crate).
//
// It is never read from the record's reason: that is the session's wording, often a standing one carried from push to push, and it
// can name a cause the gate never had. Read by their reasons, 60% of the escapes were laid to unstarted tasks; of 12 replayed, the
// gate had held no such task's block in any, and nothing at all in 7.
//
// The record names the place too (`plan-gate push`, `plan-gate tick <feature>`), and the place says what was judged there: at a
// push the sections of the ticked tasks, at a tick those of the asked task and of the tasks ticked before it, at both the blocks
// outside every task's section. A tick's record also names the task asked for (`task`), and the tick escapes are counted by it; the
// oldest records have none and are counted apart.

use std::collections::BTreeMap;

use serde_json::Value;

// What one honored escape's record says the gate held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Class {
    // No `held` list: a record older than the field, or a push recorded with no range.
    NotRecorded,
    // An empty list: the gate listed no feature.
    Nothing,
    // Rows, none with a block: the plan or its review record is missing, a procedure's close-out is owed, or the push was held at a
    // review tier past `builder`, whose rows list no blocks.
    NoBlock,
    // A block held at a push.
    Push,
    // A block held at a tick.
    Tick,
}

// Every class, in the order the count prints them.
const ALL: [Class; 5] = [
    Class::NotRecorded,
    Class::Nothing,
    Class::NoBlock,
    Class::Push,
    Class::Tick,
];

impl Class {
    const fn label(self) -> &'static str {
        match self {
            Self::NotRecorded => "held not recorded (a record before 451 T262)",
            Self::Nothing => "nothing held",
            Self::NoBlock => "a plan or its review record missing, no block listed",
            Self::Push => "at a push: blocks held, of ticked tasks or outside every task",
            Self::Tick => "at a tick: blocks held, of the asked task, of tasks ticked before it or outside every task",
        }
    }
}

// The class of a bypass record; None for a record of another escape (the plan gate's `decide-defer` among them, which is the
// decide lint's `DEFER_FORM_OK` and carries no `held`).
pub(super) fn class(record: &Value) -> Option<Class> {
    let target = record.get("target").and_then(Value::as_str)?;
    let tick = target.starts_with("plan-gate tick ");
    if !tick && target != "plan-gate push" {
        return None;
    }
    let Some(rows) = record.get("held").and_then(Value::as_array) else {
        return Some(Class::NotRecorded);
    };
    if rows.is_empty() {
        return Some(Class::Nothing);
    }
    let block = rows.iter().any(|row| {
        row.get("blocks")
            .and_then(Value::as_array)
            .is_some_and(|blocks| !blocks.is_empty())
    });
    Some(match (block, tick) {
        (false, _) => Class::NoBlock,
        (true, false) => Class::Push,
        (true, true) => Class::Tick,
    })
}

// The task a tick's escape record asked for: `Named` with `<feature> <task>` (the feature from its place), `Unnamed` for a record
// older than the `task` field.
enum TickTask {
    Named(String),
    Unnamed,
}

// The tick's task of a record, None for a record of no tick.
fn tick_task(record: &Value) -> Option<TickTask> {
    let feature = record
        .get("target")
        .and_then(Value::as_str)?
        .strip_prefix("plan-gate tick ")?;
    Some(
        record
            .get("task")
            .and_then(Value::as_str)
            .map_or(TickTask::Unnamed, |task| {
                TickTask::Named(format!("{feature} {task}"))
            }),
    )
}

// The count's lines over every bypass record: none where no record is a plan-gate escape, else a heading and each class's count,
// then the tick escapes by the task asked, most first.
pub(super) fn lines(records: &[Value]) -> Vec<String> {
    let classes: Vec<Class> = records.iter().filter_map(class).collect();
    if classes.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!(
        "  PLAN_REVIEW_OK escapes by what the plan gate held (each record's `held` list, never its reason) - {} records",
        classes.len()
    )];
    for c in ALL {
        let n = classes.iter().filter(|k| **k == c).count();
        out.push(format!("  {n:>6}  {}", c.label()));
    }
    let ticks: Vec<TickTask> = records.iter().filter_map(tick_task).collect();
    if ticks.is_empty() {
        return out;
    }
    out.push(format!(
        "  PLAN_REVIEW_OK escapes at a tick by the task asked (each record's `task`, 474 T12) - {} records",
        ticks.len()
    ));
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for tick in &ticks {
        if let TickTask::Named(task) = tick {
            *by.entry(task).or_default() += 1;
        }
    }
    let mut rows: Vec<(&str, usize)> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    out.extend(rows.iter().map(|(task, n)| format!("  {n:>6}  {task}")));
    let none = ticks
        .iter()
        .filter(|t| matches!(t, TickTask::Unnamed))
        .count();
    if none > 0 {
        out.push(format!(
            "  {none:>6}  no task recorded (a record before 474 T12)"
        ));
    }
    out
}
