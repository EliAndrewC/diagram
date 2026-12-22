// PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE BUILDERS' SCHEDULING POLICY AND ITS ONE READER: the order of the work is a record that the tooling follows, so that no session
// has to remember it. The record is [`FILE`] at the clone's top, read by [`read`]; [`ranked`] ranks every piece of work a free builder
// could take now - each queue's READY entries that overlap nothing in flight, the lane's open repairs, and the open tasks no queue
// line names that a class or a feature's form puts forward - and every handout path asks it.
//
// THE RECORD, one line each, a `#` line a comment; every line carries the GM's words after `note=`, dated, since only his words set
// it:
//
// ```text
// class measurement note=<his words> a measurement, right after a feature `first` - the first class line or none
// class perf note=<his words>        performance work first, of any feature (its [perf] tag or its PERF=1 checklist)
// class bugfix note=<his words>      a process bugfix - a box tagged [bugfix] (make task-add BUGFIX=1), a defect's fix
// <key> first note=<his words>       its every task after the showstoppers, ahead of every class and form
// <key> all note=<his words>         the feature gets every builder it can use; others get what is left
// <key> floor <n> note=<his words>   the feature always holds <n>; past them it fills only uncontended trees
// <key> share note=<his words>       the default form of every feature the record does not name
// ```
//
// A record with no class line keeps the default's three (measurement, perf, then bugfix): a line giving one feature its form never
// silently drops the standing performance-first rule. `class none note=<his words>`, alone among class lines, ranks no class.
//
// THE BLOCKING CLASS, no record's line: a box tagged [`BLOCKING_TAG`] (make task-add BLOCKING=1) - a defect that breaks the lane, a
// runner, a guard's named escape or the tools every session runs - ranks above every class the record names, `class none` too, since
// it holds up all other work. The record cannot name or move it: `class blocking` is refused as a line.
//
// THE DETECTION CLASS, no record's line either: a box tagged [`DETECTION_TAG`] (make task-add DETECTION=1) - a task closing a gap in
// the tools that a session found by hand - ranks above blocking, first after an owed repair; `make prioritize`'s names stand before it.
//
// THE MEASUREMENT CLASS, a record line: where the record names `class measurement`, a measurement - a box tagged
// [`l7r_base::names::MEASUREMENT_TAG`] or `[measure]`, a line [`l7r_lane::builder_brief::measurement`] reads as one, a queue entry
// briefed KIND=measurement ([`measurement`]) - ranks right after a feature `first`, ahead of every other class the record names. Its
// place is fixed, so the line must stand first among the class lines.
//
// THE RANK, the first difference decides ([`Ranked::key`]):
// 0. AN OWED REPAIR OR FIX-UP of the lane: first of all, whatever its task's class ([`Ranked::class`] keeps it), since an open batch
//    cannot land without it;
// 1. THE CLASS: detection work first, then blocking, then a feature `first` (1d), then measurement; then a class line's work before
//    any other, in the record's order of class lines, so a class outranks every form but `first`;
//    1b. A PERFORMANCE TASK'S EXPECTED BENEFIT, within the perf class: its line's `[benefit: <n> min/day|turns/day, <source>]`
//    ([`benefit`]), the larger first, an unestimated task after every estimated one, then the steps below;
//    1c. A BUGFIX OVER SMALL PERFORMANCE WORK: a perf estimate under [`benefit::PERF_OVER_BUGFIX_MIN`] ranks just after the bugfix
//    class (where the record puts bugfix after perf), and a `[bugfix]` whose line names a stopped lane, runner or landing
//    ([`stopped`]) ranks as blocking ([`ranks_blocking`]);
//    1d. A FEATURE `first`: its every task ranks after the showstoppers (step 0, detection, blocking) and ahead of the measurement
//    class, every other class the record names and every other form, in [`Class::First`], its own tasks in class perf's order (benefit,
//    the larger first; PERF_OVER_BUGFIX_MIN unread);
// 2. THE FEATURE'S FORM: a floor not yet met (`floor <n>` holding fewer than `<n>` trees), then `all`, then `share`, then a floor met.
//    A floor below `all` would let an `all` feature starve it, and a floor is a guarantee;
// 3. THE CALLER'S OWN FEATURE (`prefer`: `make builder-done`'s and `make builder-next`'s tree), within one form;
// 4. THE FEATURE'S NAME ORDER (the pool-idle guard's walk over `queues()`), within one form;
// 5. WITHIN ONE FEATURE: its queue's entries in their own order, then its unlisted tasks in `tasks.md`'s order; repairs, all at
//    step 0, by steps 1b to 4 as other work is, and within one feature by their number. A queue's own order is this step and no
//    more: it never puts an entry above a class, inside its feature or out.
//
// THE DEFAULT, where [`FILE`] is absent: `class measurement`, then `class perf`, then `class bugfix`, every feature `share`. A
// malformed record reads as the default too, with its errors in [`Read::why`] for every reader to say: a broken record never silently
// hands out by an order nobody wrote.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Board, Unlisted};
use l7r_base::builder_pool::Tree;

// work already handed in, passed over and named owed its tick or its promotion
pub mod on_main;
// a hand-in message's `Completes:` and `Leaves open:` lines, which `on_main` and the lane share
pub mod completes;
// the benefit field performance work ranks by
pub mod benefit;
// a closed feature's open boxes, and a bugfix line read for a stopped lane, runner or landing
pub mod closed;
pub mod stopped;
// work checked against every held tree by the paths its line names
pub mod held;
// the work passed over with why, and the sizing's set-aside beside it
pub mod passed;
// a close-out under way elsewhere
pub mod closing;
// a task its run-list builder found too early, and one whose hand-in its feature's open tooling fix would refuse, passed over
pub mod early;
mod fix_wait;
use passed::refusal;
pub use passed::{set_aside, Passed, Unsized};

mod spec_reads;
#[cfg(test)]
use spec_reads::LISTED;
use spec_reads::{boxes, boxes_by, dir_of};
mod blocked;
mod half;
mod ranked;
pub use ranked::{ranked, ranked_in};
mod departure;
pub use departure::{asked, departs, departs_from, handout};
pub mod kept;
pub mod queued;
pub mod run;
pub(in crate::builder_queue) use run::feature_dir;
pub mod unpromoted;

// The record, relative to the clone's top.
pub const FILE: &str = "docs/settings/builder-policy.txt";
// The bugfix class's tag on a task's box, among the bracketed tags after its id.
pub const BUGFIX_TAG: &str = "[bugfix]";
// The blocking class's tag, read as [`BUGFIX_TAG`] is.
pub const BLOCKING_TAG: &str = "[blocking]";
// The detection class's tag: a task closing a gap the session found by hand, read as [`BUGFIX_TAG`] is.
pub const DETECTION_TAG: &str = "[detection]";

// A class of task ranked before every feature's other work.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Class {
    Perf,
    Bugfix,
    // A task that ranks as blocking ([`ranks_blocking`]): above every class the record names, never a record line.
    Blocking,
    // A `[detection]` box: above blocking, first after an owed repair, never a record line.
    Detection,
    // A task of a feature whose form is `first`: after blocking, above every class the record names; a form, no class line.
    First,
    // A measurement, where the record names the class: after a feature `first`, ahead of perf.
    Measurement,
}

impl Class {
    fn word(self) -> &'static str {
        match self {
            Self::Measurement => "measurement",
            Self::Perf => "perf",
            Self::Bugfix => "bugfix",
            Self::Blocking => "blocking",
            Self::Detection => "detection",
            Self::First => "first",
        }
    }
}

// A feature's form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Form {
    // Every task after the showstoppers, ahead of every class and form.
    First,
    All,
    Floor(usize),
    Share,
}

// The policy as read.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Policy {
    // The class lines, in the record's order.
    pub classes: Vec<Class>,
    // Each named feature's form, by its key.
    pub features: BTreeMap<String, Form>,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            classes: vec![Class::Measurement, Class::Perf, Class::Bugfix],
            features: BTreeMap::new(),
        }
    }
}

impl Policy {
    // The form of the feature keyed `key`.
    #[must_use]
    pub fn form(&self, key: &str) -> Form {
        self.features.get(key).copied().unwrap_or(Form::Share)
    }
}

// One line as a class or a feature's form, or why it is neither; `classed` says a class line came before (`class none` one too).
fn line(p: &mut Policy, raw: &str, classed: &mut bool) -> Result<(), String> {
    let (head, note) = raw.split_once(" note=").unwrap_or((raw, ""));
    if note.trim().is_empty() {
        return Err(
            "it carries no note=<the GM's words, dated>: only his words set the policy".to_owned(),
        );
    }
    let words: Vec<&str> = head.split_whitespace().collect();
    match words[..] {
        ["class", c] => {
            let class = match c {
                "perf" => Some(Class::Perf),
                "bugfix" => Some(Class::Bugfix),
                "measurement" if *classed => return Err("class measurement is the first class line: it ranks right after a feature `first`, ahead of every other class (477 T649, 501 T23)".to_owned()),
                "measurement" => Some(Class::Measurement),
                "none" => None,
                "blocking" => return Err("class blocking is no record line: a [blocking] task ranks above every class by the GM's standing rule (461 T228), whatever the record says".to_owned()),
                "detection" => return Err("class detection is no record line: a [detection] task ranks first after an owed repair by the GM's rule of 2026-12-16 (477 T626), whatever the record says".to_owned()),
                _ => return Err(format!("`{c}` is no class (measurement, perf, bugfix, none)")),
            };
            if *classed && (class.is_none() || p.classes.is_empty()) {
                return Err("class none stands alone: no other class line beside it".to_owned());
            }
            if class.is_some_and(|k| p.classes.contains(&k)) {
                return Err(format!("class {c} is given twice"));
            }
            *classed = true;
            p.classes.extend(class);
        }
        [key, ref rest @ ..] if !key.is_empty() && key.chars().all(|c| c.is_ascii_digit()) => {
            let form = match rest {
                ["all"] => Form::All,
                ["first"] => Form::First,
                ["share"] => Form::Share,
                ["floor", n] => Form::Floor(n.parse().ok().filter(|n| *n > 0).ok_or(format!(
                    "`floor {n}`: a floor is a count of builders, 1 or more"
                ))?),
                _ => {
                    return Err(format!(
                        "`{}` is no form (all, first, floor <n>, share)",
                        rest.join(" ")
                    ))
                }
            };
            if p.features.insert(key.to_owned(), form).is_some() {
                return Err(format!("feature {key} is given twice"));
            }
        }
        _ => {
            return Err(
                "no line of the policy (class <measurement|perf|bugfix>, or <feature key> all|first|floor <n>|share)"
                    .to_owned(),
            )
        }
    }
    Ok(())
}

// The record's text as a policy.
//
// # Errors
// Every malformed line, one each: `docs/settings/builder-policy.txt line <n>: <why>: <the line>`.
pub fn parse(text: &str) -> Result<Policy, String> {
    let mut p = Policy {
        classes: Vec::new(),
        features: BTreeMap::new(),
    };
    let (mut errors, mut classed) = (Vec::new(), false);
    for (i, raw) in text.lines().enumerate() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Err(why) = line(&mut p, l, &mut classed) {
            errors.push(format!("{FILE} line {}: {why}: {l}", i + 1));
        }
    }
    if !classed {
        p.classes = Policy::default().classes;
    }
    if errors.is_empty() {
        Ok(p)
    } else {
        Err(errors.join("\n"))
    }
}

// The policy a reader ranks by, and why it is the default where it is.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Read {
    pub policy: Policy,
    // Empty where the record was read; else the record's errors (the default ranks meanwhile).
    pub why: String,
    // The record is absent: the default ranks.
    pub absent: bool,
}

// The record of the clone at `clone` ([`FILE`]), the default where it is absent or malformed (the module's doc).
#[must_use]
pub fn read(clone: &Path) -> Read {
    let Ok(text) = std::fs::read_to_string(clone.join(FILE)) else {
        return Read {
            absent: true,
            ..Read::default()
        };
    };
    match parse(&text) {
        Ok(policy) => Read {
            policy,
            ..Read::default()
        },
        Err(why) => Read {
            why: format!("{why}\nthe default policy ranks until it is mended (class measurement, class perf, class bugfix, every feature share)"),
            ..Read::default()
        },
    }
}

// Is a task a process bugfix? Its line carries [`BUGFIX_TAG`] among the bracketed tags right after its id (`- [ ] T85 [P] [bugfix]
// ...`), never one its title only quotes. `title` is the line after the id. By the tag alone: a task building a mechanism is never in
// the class by its subject. The tags are read as `l7r_records::features::waits`' `PERF_TAG` reads them: each `[...]`, a space inside one too, followed by one
// or more spaces or the line's end.
#[must_use]
pub fn bugfix(title: &str) -> bool {
    tagged(title, BUGFIX_TAG)
}

// Is a task blocking? Its line carries [`BLOCKING_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads.
#[must_use]
pub fn blocking(title: &str) -> bool {
    tagged(title, BLOCKING_TAG)
}

// Does a task RANK as blocking? Its line is tagged [`BLOCKING_TAG`], or it is a [`bugfix`] whose line names a stopped lane, runner or
// landing ([`stopped::names_a_stop`]). The ranking's reading; the direct route and the filing hooks read the tag.
#[must_use]
pub fn ranks_blocking(title: &str) -> bool {
    blocking(title) || (bugfix(title) && stopped::names_a_stop(title))
}

// Is a task a detection? Its line carries [`DETECTION_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads: a gap the
// session found by hand, closed so a tool finds the next one.
#[must_use]
pub fn detection(title: &str) -> bool {
    tagged(title, DETECTION_TAG)
}

// Is a task a measurement? Its line is read as one by [`l7r_lane::builder_brief::measurement`], the reading that briefs it
// KIND=measurement: a `[measurement]` or `[measure]` tag, an opening `measure`, `re-measure` or `trace`, or `first measure` or
// `measure first` anywhere. `title` is the line after the id.
#[must_use]
pub fn measurement(title: &str) -> bool {
    l7r_lane::builder_brief::measurement(&format!("- [ ] T {title}")).is_some()
}

// Does `title` carry `mark` (`[word]`) among its leading bracketed tags ([`bugfix`]'s reading)?
// A moved line's old reference, `(moved from 477 T241)` or an earlier move's `(470 T86)`, stands right after the id, before the tags:
// passed over, so a moved task keeps its class.
fn tagged(title: &str, mark: &str) -> bool {
    let mut rest = title;
    if let Some((inside, after)) = rest.strip_prefix('(').and_then(|r| r.split_once(')')) {
        let reference = inside.strip_prefix("moved from ").unwrap_or(inside);
        if l7r_records::features::moved::parse(&format!("{reference}\t{reference}\t-")).is_ok() {
            rest = after.trim_start_matches(' ');
        }
    }
    while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        if !(after.is_empty() || after.starts_with(' ')) {
            return false;
        }
        if mark.get(1..mark.len() - 1) == Some(tag) {
            return true;
        }
        rest = after.trim_start_matches(' ');
    }
    false
}

// Where a piece of work comes from, in its rank within one feature (the module's step 5).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    // The lane's repair entry `r<n>`, ranked by its number - its filing order - and never as text, which would put r10 before r2; an id
    // that is no `r<n>` stands after the numbered ones, by its text.
    Repair(String),
    // A queue entry, by its line.
    Entry(usize),
    // An open task no queue line names, by its place among the feature's boxes.
    Unlisted(usize),
}

impl Source {
    // The rank: the kind, then its number, then a repair's id as written.
    fn order(&self) -> (u8, usize, &str) {
        match self {
            Self::Repair(id) => {
                let n = id.strip_prefix('r').and_then(|n| n.parse().ok());
                (0, n.unwrap_or(usize::MAX), id)
            }
            Self::Entry(n) => (1, *n, ""),
            Self::Unlisted(n) => (2, *n, ""),
        }
    }
}

impl Ord for Source {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order().cmp(&other.order())
    }
}

impl PartialOrd for Source {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

// A piece of work a free builder could take now.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "five independent class marks a task line carries (perf, bugfix, blocking, detection, measurement), each read alone by the policy"
)]
pub struct Work {
    // The feature's key, which orders features as their directories' names do (`45-` before `451-`, `451-` before `9-`).
    pub key: String,
    pub tasks: Vec<String>,
    pub source: Source,
    // The command that hands it out: `make builder-brief ...`, or a tick-only task's `make tick`.
    pub command: String,
    // The classes its tasks are in.
    pub perf: bool,
    pub bugfix: bool,
    // A task among them that ranks as blocking ([`ranks_blocking`]): above every class the record names.
    pub blocking: bool,
    // A `[detection]` task among them: first after an owed repair, above blocking.
    #[serde(default)]
    pub detection: bool,
    // A measurement among them ([`measurement`], or a queue entry briefed KIND=measurement): after a feature `first`, where the record
    // names the class.
    #[serde(default)]
    pub measurement: bool,
    // The expected benefit its tasks' lines carry, the largest ([`benefit::of`]): its rank value ([`benefit::Benefit::milli`]) and
    // as a reader is told it; none where no task carries one.
    pub benefit: Option<(u64, String)>,
}

// The largest benefit of `titles`' lines, as [`Work::benefit`] holds it. Over a `dyn` iterator so it is built once: with a copy for
// each caller's iterator type, the copy of a caller with no estimated line would read as uncovered code.
fn benefit_of(titles: &mut dyn Iterator<Item = &str>) -> Option<(u64, String)> {
    titles
        .filter_map(benefit::of)
        .map(|b| (b.milli(), b.said()))
        .max_by_key(|(m, _)| *m)
}

impl Work {
    // As a reader names it: `461 T81`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.tasks.join(","))
    }
}

// A piece of work with its rank and why.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ranked {
    pub work: Work,
    // The class that ranks it, if any.
    pub class: Option<Class>,
    pub form: Form,
    // The rank, smallest first (the module's steps 1-5; the second, step 1b, a perf task's benefit, larger first, none last).
    pub key: (
        usize,
        std::cmp::Reverse<Option<u64>>,
        usize,
        bool,
        String,
        Source,
    ),
    // Why it stands where it does, for a refusal or a list.
    pub why: String,
    // [`Ranked::why`] without its feature, for a reader the work's own name already tells it (`share`, `class perf first, then
    // share`): the pool-idle block.
    pub short: String,
}

// A form's tier within its rank and what it says, with `holds` the trees its feature holds.
fn form_tier(form: Form, holds: usize) -> (usize, String) {
    match form {
        Form::Floor(n) if holds < n => (0, format!("floor {n}, {holds} held: its guarantee")),
        Form::First => (
            1,
            "first: after the showstoppers, ahead of every class and form".to_owned(),
        ),
        Form::All => (1, "all: every builder it can use".to_owned()),
        Form::Share => (2, "share".to_owned()),
        Form::Floor(n) => (
            3,
            format!("floor {n}, {holds} held: only an uncontended tree"),
        ),
    }
}

// The rank of `w` under `p`, with `held` the trees each feature holds and `prefer` the caller's feature key.
fn rank_of(p: &Policy, w: Work, held: &BTreeMap<String, usize>, prefer: &str) -> Ranked {
    // a feature's own perf tasks are never under the line where its form is `first`: the form outranks both classes
    let first = p.form(&w.key) == Form::First;
    let small = w.perf
        && !first
        && w.benefit
            .as_ref()
            .is_some_and(|(m, _)| benefit::under_line(*m));
    let at = |c: Class| p.classes.iter().position(|x| *x == c);
    // the slots: detection 0, blocking 1, a feature `first` 2 (its measurements among its tasks), a measurement 3 where the record names
    // the class; the record's classes at 2i + 4 for its i-th, so every other slot stands empty and the one after bugfix's can hold a
    // perf task under the line
    let class = if w.detection {
        Some((0, Class::Detection))
    } else if w.blocking {
        Some((1, Class::Blocking))
    } else if first {
        Some((2, Class::First))
    } else if w.measurement && at(Class::Measurement).is_some() {
        Some((3, Class::Measurement))
    } else {
        p.classes
            .iter()
            // the measurement class has its own branch above, so it is matched by neither
            .position(|c| {
                (*c == Class::Perf && w.perf && !small) || (*c == Class::Bugfix && w.bugfix)
            })
            .map(|i| (2 * i + 4, p.classes[i]))
            .or_else(|| {
                let perf = at(Class::Perf).filter(|_| small)?;
                Some(match at(Class::Bugfix).filter(|b| *b > perf) {
                    Some(b) => (2 * b + 5, Class::Perf),
                    None => (2 * perf + 4, Class::Perf),
                })
            })
    };
    let demoted = small
        && matches!(class, Some((_, Class::Perf)))
        && at(Class::Bugfix)
            .zip(at(Class::Perf))
            .is_some_and(|(b, f)| b > f);
    let form = p.form(&w.key);
    let (tier, said) = form_tier(form, held.get(&w.key).copied().unwrap_or(0));
    let benefit = w
        .benefit
        .as_ref()
        .filter(|_| matches!(class, Some((_, Class::Perf | Class::First))));
    let line = if demoted {
        format!(
            " under the {} min/day line, after class bugfix",
            benefit::PERF_OVER_BUGFIX_MIN
        )
    } else {
        String::new()
    };
    let worth = benefit.map_or(String::new(), |(_, b)| format!(", benefit {b}{line}"));
    // an owed repair or fix-up of the lane ranks first of all, its task's class kept beside it
    let owed = match &w.source {
        Source::Repair(id) => Some(id.as_str()),
        _ => None,
    };
    let (why, short) = match (owed, class) {
        (Some(id), _) => (
            format!(
                "an owed repair ({id}) of the lane, its batch's critical path, first of all, then feature {} ({said})",
                w.key
            ),
            format!("an owed repair ({id}) first of all, then {said}"),
        ),
        (None, Some((_, Class::First))) => (
            format!("feature {} {said}{worth}", w.key),
            format!("first: ahead of every class{worth}"),
        ),
        (None, Some((_, c))) => (
            format!(
                "class {}{worth} first, then feature {} ({said})",
                c.word(),
                w.key
            ),
            format!("class {}{worth} first, then {said}", c.word()),
        ),
        (None, None) => (format!("feature {} ({said})", w.key), said),
    };
    Ranked {
        class: class.map(|(_, c)| c),
        form,
        key: (
            // 0 an owed repair, then the class's slot plus one, then no class
            if owed.is_some() {
                0
            } else {
                class.map_or(2 * p.classes.len() + 4, |(i, _)| i) + 1
            },
            std::cmp::Reverse(benefit.map(|(m, _)| *m)),
            tier,
            prefer.is_empty() || w.key != prefer,
            w.key.clone(),
            w.source.clone(),
        ),
        why,
        short,
        work: w,
    }
}

// THE RANKING, pure: `work` under `p`, the trees `held` counted for each feature, `prefer` the caller's feature key - best first.
#[must_use]
pub fn rank(p: &Policy, work: Vec<Work>, held: &[Tree], prefer: &str) -> Vec<Ranked> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for t in held.iter().filter(|t| !t.free()) {
        *count.entry(t.feature.clone()).or_default() += 1;
    }
    let mut out: Vec<Ranked> = work
        .into_iter()
        .map(|w| rank_of(p, w, &count, prefer))
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

// Each board's READY entries that overlap nothing in flight ([`super::Next::free`]) as work, less those whose brief the sizing
// refuses ([`set_aside`]).
fn entries(boards: &[Board]) -> Vec<Work> {
    let mut out = Vec::new();
    for b in boards {
        for &i in &b.next.free {
            let e = &b.entries[i];
            if refusal(e).is_some() {
                continue;
            }
            let title = |t: &String| b.facts.open.get(t).map_or("", String::as_str);
            // an entry whose every task only ticks others is the session's make tick
            let ticks = e
                .tasks
                .iter()
                .all(|t| l7r_lane::builder_brief::tick_only(&format!("- [ ] {t} {}", title(t))));
            out.push(Work {
                key: b.key.clone(),
                tasks: e.tasks.clone(),
                source: Source::Entry(e.line),
                command: if ticks {
                    tick_command(&b.key, &e.tasks)
                } else {
                    e.command(&b.key)
                },
                perf: e.tasks.iter().any(|t| b.facts.perf.contains(t)),
                bugfix: e.tasks.iter().any(|t| bugfix(title(t))),
                blocking: e.tasks.iter().any(|t| ranks_blocking(title(t))),
                detection: e.tasks.iter().any(|t| detection(title(t))),
                // a measurement by its line, or an entry briefed KIND=measurement
                measurement: e.kind == "measurement"
                    || e.tasks.iter().any(|t| measurement(title(t))),
                benefit: benefit_of(&mut e.tasks.iter().map(title)),
            });
        }
    }
    out
}

// The tasks each feature's queue names, any state, by key.
fn listed(boards: &[Board]) -> BTreeMap<&str, BTreeSet<&String>> {
    boards
        .iter()
        .map(|b| {
            (
                b.key.as_str(),
                b.entries.iter().flat_map(|e| &e.tasks).collect(),
            )
        })
        .collect()
}

// The facts [`gather`] reads besides the boards: the clone, its pool's held trees, its done refs and its lane's ready repairs.
pub struct Ground<'a> {
    pub clone: &'a Path,
    pub held: &'a [Tree],
    // The hand-in refs' names, `<key>-<task>` ([`super::Reads::refs`]).
    pub uncarried: BTreeSet<String>,
    pub repairs: Vec<super::repairs::Repair>,
    // The open performance tasks no queue line names ([`super::unlisted`]).
    pub unlisted: Vec<Unlisted>,
    // The open process bugfixes of every active feature, `<key> <task>` ([`crate::builder_queue::readings::open_bugfix`]), the
    // blocking, detection and measurement boxes among them: a class ranks across every feature, so one no queue line names is named as
    // performance work is.
    pub bugfixes: BTreeSet<String>,
    // The Makefile's targets, by which an unlisted task's kind is read ([`l7r_lane::builder_brief::mechanism`]).
    pub known: BTreeSet<String>,
    // The tasks handed in, `<key> <task>`, their box open ([`on_main`]): owed their tick, their hand-in on origin/main or develop, or
    // their promotion, on staging alone.
    pub on_main: BTreeSet<String>,
    // The tasks, `<key> <task>`, whose last hand-in on a branch leaves them open with their rest filed as a task still open, each
    // by name ([`on_main::left`]): passed over as waiting on that rest, which waits on none of them.
    pub left: BTreeMap<String, on_main::Left>,
    // The keys of the open features no queue names ([`crate::builder_queue::readings::open_unqueued`]): their boxes are their list.
    pub unqueued: BTreeSet<String>,
    // Why [`Ground::unqueued`] could not be read, where it could not: its features are then named by this, never as set down.
    pub unqueued_err: Option<String>,
    // The ranking's shared reads, its spec files read once ([`super::Reads::spec`]).
    pub reads: &'a super::Reads,
}

// The unlisted open tasks of a feature the policy puts forward (`first`, `all`, a floor not met, or one no queue names), a class's
// unlisted ones and the run list's: open boxes no queue line names, no tree holds and no done ref keeps, each named by the command
// that hands it out.
fn unlisted_of(p: &Policy, g: &Ground, boards: &[Board], passed: &mut Vec<Passed>) -> Vec<Work> {
    let names = listed(boards);
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for t in g.held.iter().filter(|t| !t.free()) {
        *count.entry(t.feature.as_str()).or_default() += 1;
    }
    let forward = |key: &str| {
        g.unqueued.contains(key)
            || match p.form(key) {
                Form::All | Form::First => true,
                Form::Floor(n) => count.get(key).copied().unwrap_or(0) < n,
                Form::Share => false,
            }
    };
    let perf: BTreeSet<String> = g.unlisted.iter().map(|u| u.tasks.clone()).collect();
    let mut keys: BTreeSet<String> = p.features.keys().filter(|k| forward(k)).cloned().collect();
    keys.extend(g.unqueued.iter().cloned());
    // a task the run list names is put forward whatever its feature's form or class
    let run: BTreeSet<String> = run::listed(g).into_iter().collect();
    // an unlisted bugfix of any active feature is named with its class, as performance work is
    let classed = |t: &String| perf.contains(t) || g.bugfixes.contains(t) || run.contains(t);
    keys.extend(
        perf.iter()
            .chain(&g.bugfixes)
            .chain(&run)
            .filter_map(|t| t.split(' ').next().map(str::to_owned)),
    );
    let mut out = Vec::new();
    let mut lands = crate::builder_queue::readings::Lands::new();
    let halves = half::open(g.reads.hand_ins());
    for key in keys {
        let Some(dir) = dir_of(g.clone, &key) else {
            continue;
        };
        let (open, plan) = boxes(&dir, g.reads);
        // an unlisted task that cannot start is no pick: a feature a ruling holds names none, and a task a ruling holds by name, a
        // parked stage's, or one that waits (the set-down hook's own reading) is passed over
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if crate::builder_queue::readings::holds::held(g.clone, &name).is_some() {
            continue;
        }
        // each hold is said by its own name; where a hand-in left a task open and filed its rest as a new task, the new one does not
        // wait on the one left open
        let holds = blocked::Holds::of(g, &key, &name, &open);
        for (k, (id, title)) in open.iter().enumerate() {
            let is_perf = perf.contains(&format!("{key} {id}"))
                || crate::builder_queue::perf::performance(id, title, &plan);
            let quiet = names.get(key.as_str()).is_some_and(|l| l.contains(id))
                || g.held
                    .iter()
                    .any(|t| t.feature == key && t.tasks.contains(id))
                || g.uncarried.contains(&format!("{key}-{id}"));
            // an open task dropped here is said, with why; a feature not put forward by the one condition that holds it back
            let why = if quiet {
                None
            } else if let Some(commit) = halves.get(&(key.as_str(), id.as_str())) {
                // its build half is handed in: never offered as a second one, even where its commit's ref is gone
                Some(half::why(&key, id, commit))
            } else if !(forward(&key) || classed(&format!("{key} {id}"))) {
                // set down is said only where its log says so, each other cause by its own name
                let held = super::unqueued::not_forward(
                    &g.reads.spec(&dir, "spec.md"),
                    super::unqueued::foreign_queue(&dir),
                    crate::builder_queue::readings::set_down_since_start(&holds.common, &name),
                    g.unqueued_err.as_deref(),
                );
                Some(format!(
                    "its feature is not put forward ({held}), only its class work offered"
                ))
            } else {
                holds.on((id, title), &mut lands)
            };
            if let Some(why) = why.clone() {
                passed.push(Passed {
                    name: format!("{key} {id}"),
                    why,
                });
            }
            if quiet || why.is_some() {
                continue;
            }
            out.push(unlisted_work(g, &key, (k, id, title), is_perf));
        }
    }
    out
}

// The NOTE a tick-only task's `make tick` carries.
pub const TICK_NOTE: &str =
    "<the owed ticks it names, each made first by its make tick line make builder-next lists>";

// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// THE SESSION'S COMMAND FOR A TICK-ONLY PIECE ([`l7r_lane::builder_brief::tick_only`]): `make tick` of each of its `tasks` in feature
// `key`, never a `make builder-brief` - a pool tree may not tick, and the lane's runner takes only a brief (`run::runners`, the lane
// crate's `dispatch::run::listed`), so the session's offer names it.
fn tick_command(key: &str, tasks: &[String]) -> String {
    tasks
        .iter()
        .map(|t| format!("make tick F={key} T={t} NOTE=\"{TICK_NOTE}\""))
        .collect::<Vec<_>>()
        .join(" && ")
}

// One unlisted open task as work, briefed by the kind its line implies.
fn unlisted_work(
    g: &Ground,
    key: &str,
    (k, id, title): (usize, &String, &String),
    is_perf: bool,
) -> Work {
    let line = format!("- [ ] {id} {title}");
    // a line that implies a measurement is offered KIND=measurement with its MEASURES=, ahead of a mechanism: the measurement is
    // split off and comes first
    let measures = l7r_lane::builder_brief::measurement(&line);
    let kind = match measures {
        Some(n) => format!("measurement MEASURES={n}"),
        // PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
        None if l7r_lane::builder_brief::mechanism(&line, &g.known).is_some() => {
            "build-half".to_owned()
        }
        None => "fix".to_owned(),
    };
    Work {
        key: key.to_owned(),
        tasks: vec![id.clone()],
        source: Source::Unlisted(k),
        // the brief that hands it out, as a READY entry's command is: an unlisted task needs no queue line first. A tick-only task's is
        // the session's make tick, never a brief
        command: if l7r_lane::builder_brief::tick_only(&line) {
            tick_command(key, std::slice::from_ref(id))
        } else {
            format!("make builder-brief T={id} F={key} KIND={kind}")
        },
        perf: is_perf,
        bugfix: bugfix(title),
        blocking: ranks_blocking(title),
        detection: detection(title),
        measurement: measures.is_some(),
        benefit: benefit_of(&mut std::iter::once(title.as_str())),
    }
}

// The lane's ready repairs as work, each classed by its own tasks' boxes - the class kept beside it, as it ranks first of all (step 0).
fn repairs_of(g: &Ground) -> Vec<Work> {
    let mut out = Vec::new();
    for r in &g.repairs {
        let dir = dir_of(g.clone, &r.key);
        let (open, plan) = dir
            .as_deref()
            .map(|d| boxes(d, g.reads))
            .unwrap_or_default();
        let title = |t: &String| {
            open.iter()
                .find(|(id, _)| id == t)
                .map(|(_, title)| title.as_str())
        };
        let ours = |f: &dyn Fn(&String, &str) -> bool| {
            r.tasks.iter().any(|t| title(t).is_some_and(|x| f(t, x)))
        };
        out.push(Work {
            key: r.key.clone(),
            tasks: r.tasks.clone(),
            source: Source::Repair(r.id.clone()),
            command: r.command(),
            perf: ours(&|t, x| crate::builder_queue::perf::performance(t, x, &plan)),
            bugfix: ours(&|_, x| bugfix(x)),
            blocking: ours(&|_, x| ranks_blocking(x)),
            detection: ours(&|_, x| detection(x)),
            measurement: ours(&|_, x| measurement(x)),
            benefit: benefit_of(&mut r.tasks.iter().filter_map(title)),
        });
    }
    out
}

// Every piece of work a free builder could take now, unranked (the module's doc): the boards' free READY entries, the ground's
// repairs, and the unlisted tasks the policy or a class puts forward.
#[must_use]
pub fn gather(p: &Policy, g: &Ground, boards: &[Board]) -> Vec<Work> {
    gather_passed(p, g, boards).0
}

// [`gather`], with the open tasks it dropped and why ([`passed`]).
#[must_use]
pub fn gather_passed(p: &Policy, g: &Ground, boards: &[Board]) -> (Vec<Work>, Vec<Passed>) {
    let mut passed = Vec::new();
    let mut out = repairs_of(g);
    out.extend(entries(boards));
    out.extend(unlisted_of(p, g, boards, &mut passed));
    held::unclash(&mut out, g.clone, g.reads, g.held, boards, &mut passed);
    // an entry or unlisted task whose every task is handed in is owed its tick or its promotion, not a builder; a repair stays: the
    // lane's own entry, answered by its own hand-in
    let done = |w: &Work| {
        w.tasks
            .iter()
            .all(|t| g.on_main.contains(&format!("{} {t}", w.key)))
    };
    out.retain(|w| matches!(w.source, Source::Repair(_)) || !done(w));
    // a piece with a task its landed hand-in left open, its rest filed and open, waits on the rest, said with why; a repair stays, as
    // above
    out.retain(|w| {
        let why = w
            .tasks
            .iter()
            .find_map(|t| g.left.get(&format!("{} {t}", w.key)));
        match why {
            Some(why) if !matches!(w.source, Source::Repair(_)) => {
                passed.push(Passed {
                    name: w.name(),
                    why: why.why(),
                });
                false
            }
            _ => true,
        }
    });
    // the held trees are passed in, so a SCHED_OK pass on an owed repair ends once it holds a tree
    passed::held_over(&mut out, g.clone, g.reads, g.held, &mut passed);
    unpromoted::held_back(&mut out, g, &mut passed); // a line its tree's start lacks
    fix_wait::held_back(&mut out, g, &mut passed); // a task waiting on its feature's tooling fix
    closing::held_back(&mut out, g, &mut passed);
    early::held_back(&mut out, g, &mut passed); // a task its builder found too early
    (out, passed)
}

// What [`ranked`] finds.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Ranking {
    // The record as read.
    pub read: Read,
    // Every piece of work a free builder could take now, best first: the policy's pick is the first.
    pub work: Vec<Ranked>,
    // A queue that could not be read, each.
    pub unread: Vec<String>,
    // The queues read, in name order, kept so a handout path says each entry's flag and what it passed over with no second read.
    pub boards: Vec<Board>,
    // The trees held when it was read, by which a handout path judges whether a brief departs from the policy ([`departs`]).
    pub held: Vec<Tree>,
    // The tasks passed over as owed their tick, their hand-in already on origin/main or develop, or owed their promotion, on staging
    // only ([`on_main::Owed::promotion`]), in each feature's `tasks.md` order.
    pub owed: Vec<on_main::Owed>,
    // The READY entries set aside, their own brief refused by the sizing rule ([`set_aside`]).
    pub oversized: Vec<Unsized>,
    // The open tasks the ranking would offer but for one reason, with why ([`passed`]).
    pub passed: Vec<Passed>,
    // The lane's repairs as offered when it was read: a handout path says them with no second read.
    pub offered: super::repairs::Offer,
    // Every spec file read, by its path in the clone, which [`asked`] reads before the file.
    pub specs: BTreeMap<PathBuf, String>,
    // The run list standing when it was read, with what is left of it ([`run`]); none where none stands.
    #[serde(default)]
    pub run: Option<run::State>,
    // The tasks `make prioritize` ranks with no run standing, not ticked, each with its place ([`run::priority_over`]).
    #[serde(default)]
    pub priority: Vec<(usize, String)>,
}

#[cfg(test)]
mod tests;
