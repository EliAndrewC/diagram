// What a plan judgment answers for (feature 451 T84, 477 T311, T317): a tick's tasks and the blocks they cite, a push's landed and
// changed blocks - cut from `status.rs` by topic when 485 T04's procedures took it past the 1,000-line bar (check-2440, 1,004 lines).

use std::collections::{BTreeMap, BTreeSet};

use super::super::sections::{block_digest, blocks, task_sections};

// A ticked box of tasks.md or tasks-done.md and its id.
static TICKED: std::sync::LazyLock<fancy_regex::Regex> =
    std::sync::LazyLock::new(|| super::super::sections::re(r"(?m)^\s*- \[[xX]\] (T\d+[a-z]?)\b"));

// What a judgment answers for: the tasks in its scope, and those of them closed by `make task-withdraw` ([`scope_of`]).
pub(in super::super) struct Scope {
    pub(in super::super) tasks: BTreeSet<String>,
    pub(super) withdrawn: BTreeSet<String>,
    // the blocks outside every task's section it answers for: None every one (`make plan-delta`'s, a push with no base read), else
    // these keys alone - a tick's, the blocks holding a feature-level decision its section cites (477 T311, [`cited_scope`]); a
    // push's, those and the blocks it changes or removes (477 T317, [`push_scope`])
    pub(super) outside: Option<BTreeSet<String>>,
    // each task whose procedure replaces the plan review (485 T04, [`super::super::procedure::replacing`]) and its procedure's name: its own
    // blocks owed by no judgment, its close-out record by each judgment whose scope holds it ([`super::finish`])
    pub(in super::super) procedures: super::super::procedure::Replacing,
}

// The tasks a tick of `asked` answers for (feature 451 T84): `asked` and every task ticked before it - a `[x]` box of `tasks`, the
// feature's tasks.md and tasks-done.md joined. A box ticked by `make task-withdraw` (`Withdrawn YYYY-MM-DD:`, 451 T359) is among
// them and named apart: nothing was decided in its section, so its removed stub - where a review had recorded it - holds no tick
// and no push ([`super::in_scope`]), while a block that names it and has no other owner is answered for as any ticked task's is, and so
// is a removed block of its own that was NOT the unfilled stub (a box written by hand in that form, its filled section deleted).
pub(in super::super) fn scope_of(tasks: &str, asked: &[&str]) -> Scope {
    let ticked = |l: &str| TICKED.captures(l).ok().flatten().map(|c| c[1].to_owned());
    let boxes = tasks.lines().filter_map(|l| ticked(l).map(|t| (t, l)));
    let (mut all, mut withdrawn) = (BTreeSet::new(), BTreeSet::new());
    for (task, line) in boxes {
        // ...and a box ticked built inside another task's section (451 T307 part 2): its own section was never decided either
        if l7r_records::features::withdrawn_box(line)
            || super::super::inside::built_inside_box(line).is_some()
        {
            withdrawn.insert(task.clone());
        }
        all.insert(task);
    }
    all.extend(asked.iter().map(|t| (*t).to_owned()));
    Scope {
        tasks: all,
        withdrawn,
        outside: None,
        procedures: super::super::procedure::Replacing::default(),
    }
}

// The scope of a tick of `asked` (477 T311): `asked`'s own sections, and what they cite ([`super::super::show::cited`], `number` the
// feature's) - a TICKED task's section (a decision already landed, which the tick relies on) and a block outside every task's section
// that holds a cited feature-level decision (`D<n>`, as `make plan-section` finds one). An open task it names is a filing or a task
// to land later: its own tick asks its section. The rest of the plan - the preamble and summary, the ticked tasks it does not cite,
// another builder's section - is no tick's to ask; [`super::tick_held`] names it, unasked. WHY: under review-tier builder each builder's
// review clears its own section alone, so in a busy feature every other block stays owed: check-2132 refused 477 T308's tick on
// `preamble, ## Summary, ## Task sections` (2026-12-09T15:22:03Z, the lane's log) though T308's own section was CLEAR in round 1.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_scope`
pub(super) fn cited_scope(
    tasks: &str,
    asked: &[&str],
    text: &str,
    sections: &BTreeMap<String, String>,
    number: &str,
) -> Scope {
    let wide = scope_of(tasks, asked);
    let skip: Vec<String> = asked.iter().map(|t| (*t).to_owned()).collect();
    let named: Vec<String> = asked
        .iter()
        .filter_map(|t| sections.get(*t))
        .flat_map(|s| super::super::show::cited(s, number, &skip))
        .collect();
    let mut own: BTreeSet<String> = skip.into_iter().collect();
    own.extend(
        named
            .iter()
            .filter(|id| id.starts_with('T') && wide.tasks.contains(*id))
            .cloned(),
    );
    let decisions: Vec<&String> = named.iter().filter(|id| id.starts_with('D')).collect();
    let outside = blocks(text)
        .into_iter()
        .filter(|(_, body, _)| {
            decisions
                .iter()
                .any(|d| super::super::show::decision_in(body, d).is_some())
        })
        .map(|(k, ..)| k)
        .collect();
    Scope {
        tasks: own,
        withdrawn: wide.withdrawn,
        outside: Some(outside),
        procedures: super::super::procedure::Replacing::default(),
    }
}

// The scope of a push (477 T317), `tasks` and `plan` at the reference, `was` the tasks and the plan at the range's base (None: no
// base read, 451 T84's whole scope, [`scope_of`]): what the push LANDS - each task it ticks, its section and what it cites
// ([`cited_scope`]) - and what it CHANGES that a ticked task or no task owns - a ticked task's section, a block outside every task's
// section, either one it removes. A block the push leaves as it was is no push's to ask: the tick named it (477 T311) and `make
// plan-delta` bundles it. An open task's section stays its own tick's (451 T84). WHY: as 477 T311's, under review-tier builder each
// builder's review clears its own section alone, so 451 T84's scope held every push of a busy feature on blocks no landing task
// touched (477's plan.md 33 KB).
// Its `outside` takes every block the push changes, but [`super::in_scope`] reads it for a block inside no task's section alone, so
// an open task's changed block is still asked only where the scope holds that task.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_scope`
pub(in super::super) fn push_scope(
    tasks: &str,
    plan: &str,
    done: &str,
    was: Option<(&str, &str)>,
    number: &str,
) -> Scope {
    let Some((tasks_then, plan_then)) = was else {
        return scope_of(tasks, &[]);
    };
    let ticked = |t: &str| scope_of(t, &[]).tasks;
    let before = ticked(tasks_then);
    let landed: Vec<String> = ticked(tasks).difference(&before).cloned().collect();
    let landed: Vec<&str> = landed.iter().map(String::as_str).collect();
    let sections = task_sections(plan);
    // a landed section its tick archived (the promotion's tick) is read from plan-done.md for what it cites
    let mut read = task_sections(done);
    read.extend(sections.clone());
    let mut scope = cited_scope(tasks, &landed, plan, &read, number);
    let then = task_sections(plan_then);
    let wide = scope_of(tasks, &[]);
    scope.tasks.extend(
        sections
            .iter()
            .filter(|(t, s)| wide.tasks.contains(*t) && then.get(*t) != Some(*s))
            .map(|(t, _)| t.clone()),
    );
    let digests = |text: &str| -> BTreeMap<String, String> {
        blocks(text)
            .into_iter()
            .map(|(k, b, _)| (k, block_digest(&b)))
            .collect()
    };
    let (now, earlier) = (digests(plan), digests(plan_then));
    let changed = now
        .iter()
        .filter(|(k, d)| earlier.get(*k) != Some(*d))
        .map(|(k, _)| k.clone())
        .chain(earlier.keys().filter(|k| !now.contains_key(*k)).cloned());
    scope
        .outside
        .get_or_insert_with(BTreeSet::new)
        .extend(changed);
    scope
}
