// PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE BUILDERS' SCHEDULING POLICY AND ITS ONE READER (feature 461 T81, US6, FR-011; the GM, 2026-11-28: "our scheduler probably
// needs some tool-based enforcement of these kinds of prioritizations so that you don't need to remember to do the correct thing in
// the future"). The record is [`FILE`] at the clone's top, read by [`read`]; [`ranked`] ranks every piece of work a free builder
// could take now - each queue's READY entries that overlap nothing in flight, the lane's open repairs, and the open tasks no queue
// line names that a class or a feature's form puts forward - and every handout path asks it (461 T82 wires them).
//
// THE RECORD, one line each, a `#` line a comment; every line carries the GM's words after `note=`, dated, since only his words set
// it (FR-011: "a change the GM directs changes the record"):
//
// ```text
// class measurement note=<his words> a measurement, right after a feature `first` - the first class line or none (477 T649, 501 T23)
// class perf note=<his words>        performance work first, of any feature (451 FR-013's membership)
// class bugfix note=<his words>      a process bugfix - a box tagged [bugfix] (make task-add BUGFIX=1), a defect's fix
// <key> first note=<his words>       its every task after the showstoppers, ahead of every class and form (491 T01)
// <key> all note=<his words>         the feature gets every builder it can use; others get what is left
// <key> floor <n> note=<his words>   the feature always holds <n>; past them it fills only uncontended trees
// <key> share note=<his words>       the default form of every feature the record does not name
// ```
//
// A record with no class line keeps the default's three (measurement, perf, then bugfix): a line giving one feature its form never silently
// drops the standing performance-first rule. `class none note=<his words>`, alone among class lines, ranks no class.
//
// THE BLOCKING CLASS (461 T228), no record's line: a box tagged [`BLOCKING_TAG`] (make task-add BLOCKING=1) - a defect that breaks
// the lane, a runner, a guard's named escape or the tools every session runs - ranks above every class the record names, `class
// none` too (the GM's standing direct route, 2026-11-29: "if there are e.g. test failures, future runs will catch them and this is
// blocking EVERYTHING"). The record cannot name or move it: `class blocking` is refused as a line.
//
// THE DETECTION CLASS (477 T626), no record's line either: a box tagged [`DETECTION_TAG`] (make task-add DETECTION=1) - a task
// closing a gap the session found by hand - ranks above blocking, first after an owed repair (the GM 2026-12-16: "that task gets,
// like, immediately worked"); `make prioritize`'s names stand before it.
//
// THE MEASUREMENT CLASS (477 T649), a record line: where `class measurement` is the record's first class line, a measurement -
// a box tagged [`l7r_base::names::MEASUREMENT_TAG`] or `[measure]`, a line [`l7r_lane::builder_brief::measurement`] reads as one, a queue entry briefed
// KIND=measurement ([`measurement`]) - ranks right after a feature `first`, ahead of every other class (the GM 2026-12-16, 489
// request.md: "I would want measurement tasks to happen as the next priority down, even in advance of other bug fixes or tooling
// tasks or process improvements"; 501 T23 put a `first` feature ahead of it, the GM 2026-12-21, 501 request.md: first "things that I
// have said I want to come first", a compile-free measurement running at its rank in a light tree beside them). Its place is fixed, so the line must stand first among the class lines; the
// default ranks it too, since his words set it as they set perf and bugfix (the plan review, 2026-12-17).
//
// THE RANK, the first difference decides ([`Ranked::key`]):
// 0. AN OWED REPAIR OR FIX-UP of the lane (461 T234; its task line, 2026-11-30: "an owed fix-up or repair of an open batch is the
//    batch's critical path and outranks every class, [blocking] included"): first of all, whatever its task's class, which it keeps
//    and says beside (lane-34's fix-up r66 was refused at ~06:45Z as departing from the blocking pick 462 T614);
// 1. THE CLASS: detection work first, then blocking, then a feature `first` (1d), then measurement (477 T649, 501 T23); then a class line's work before any other, in the record's order of class lines - "priority over everything else
//    regardless of what feature they are attached to" (2026-11-28), so a class outranks every feature form;
//    1b. A PERFORMANCE TASK'S EXPECTED BENEFIT (461 T220), within the perf class: its line's `[benefit: <n> min/day|turns/day,
//        <source>]` ([`benefit`]), the larger first, an unestimated task after every estimated one, then the steps below as before;
//    1c. A BUGFIX OVER SMALL PERFORMANCE WORK (461 T248): a perf estimate under [`benefit::PERF_OVER_BUGFIX_MIN`] ranks just after
//    the bugfix class (where the record puts bugfix after perf), and a `[bugfix]` whose line names a stopped lane, runner or
//    landing ([`stopped`]) ranks as blocking ([`ranks_blocking`]);
//    1d. A FEATURE `first` (491 T01, plan D12; the GM 2026-12-16: "that should be our primary focus at the moment"): its every
//        task ranks after the showstoppers (step 0, detection, blocking) and ahead of the measurement class (501 T23), every
//        other class the record names and every other form, in [`Class::First`], its own tasks in class perf's order (benefit, the
//        larger first; PERF_OVER_BUGFIX_MIN unread);
// 2. THE FEATURE'S FORM: a floor not yet met (`floor <n>` holding fewer than `<n>` trees), then `all`, then `share`, then a floor met.
//    A floor below `all` would let an `all` feature starve it, which the GM's "always gets 1 builder" rules out: the floor's guarantee
//    ranks first, a DECISION of this task (the record is silent where both forms stand at once; the guarantee is the stronger word);
// 3. THE CALLER'S OWN FEATURE (`prefer`: `make builder-done`'s and `make builder-next`'s tree, 451 T313), within one form;
// 4. THE FEATURE'S NAME ORDER (the pool-idle guard's walk over `queues()`), within one form;
// 5. WITHIN ONE FEATURE: its queue's entries in their own order, then its unlisted tasks in `tasks.md`'s order; repairs, all at
//    step 0, by their feature and then their number. Until 461 T234 a repair ranked by its own task's class and feature (FR-011:
//    "below the classes"), which refused the brief of a fix-up the lane owed; `LANE_REPAIR_FIRST` is still not read here. A queue's own order
//    (462 T549's `#! order=queue`) is this step and no more: it never puts an entry above a class, inside its feature or out.
//
// THE DEFAULT, where [`FILE`] is absent: `class measurement` (477 T649), then `class perf`, then `class bugfix`, every feature `share` - the GM's standing rules
// (performance first, 2026-11-20, 451 FR-013; process bugfixes with it, 2026-11-28; measurement ahead of both, 2026-12-16). It ranks as the tooling did before it but in
// three ways: the bugfix class; an owed repair first of all, its own class kept beside (step 0, 461 T234); and a listed performance entry before an unlisted
// performance task of its feature, where the Stop block named the unlisted one first. A malformed record reads as the default too, with its errors in [`Read::why`] for every reader
// to say: a broken record never silently hands out by an order nobody wrote.
// GUARD_EDIT_OK: feature 461 T81 - a new operation, the scheduling policy record and the one reader that ranks the READY work by it

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Board, Unlisted};
use l7r_base::builder_pool::Tree;

// GUARD_EDIT_OK: feature 464 T37 - work whose hand-in is already on origin/main is passed over and named owed its tick
pub mod on_main;
// GUARD_EDIT_OK: feature 477 T27 - a hand-in message's Completes:/Leaves open: reading, which on_main and the lane share
pub mod completes;
// GUARD_EDIT_OK: feature 461 T220 - the benefit field performance work ranks by
pub mod benefit;
// GUARD_EDIT_OK: feature 461 T248 - a bugfix line read for a stopped lane, runner or landing
pub mod closed;
pub mod stopped; // GUARD_EDIT_OK: feature 470 T153 - open boxes of closed features, named passed over
                 // GUARD_EDIT_OK: feature 470 T27 - work checked against every held tree by the paths its line names
pub mod held;
// GUARD_EDIT_OK: feature 470 T68 - the work passed over with why, and the sizing's set-aside beside it
pub mod passed;
// GUARD_EDIT_OK: feature 500 T62 - a close-out under way elsewhere
pub mod closing;
// GUARD_EDIT_OK: feature 477 T643 - a task whose hand-in its feature's open tooling fix would refuse, passed over
pub mod early;
mod fix_wait; // GUARD_EDIT_OK: feature 499 T73 - a task its run-list builder found too early, held off till its reason can have changed
use passed::refusal;
pub use passed::{set_aside, Passed, Unsized};

mod spec_reads;
#[cfg(test)]
use spec_reads::LISTED;
use spec_reads::{boxes, boxes_by, dir_of}; // GUARD_EDIT_OK: 477 T356 r447 - dir_of moved to spec_reads at the 1,000-line bar
mod blocked; // GUARD_EDIT_OK: feature 489 T31 - why an unlisted task cannot start, its own module
mod half; // GUARD_EDIT_OK: feature 494 T81 - a task whose build half is handed in waits on its closing half
mod ranked; // GUARD_EDIT_OK: feature 470 T148 - the one reader moved out for the file-scale bar
pub use ranked::{ranked, ranked_in};
mod departure; // GUARD_EDIT_OK: 477 T376 - the hand-out group (asked, departs, departs_from, handout) moved out for the file-scale bar
pub use departure::{asked, departs, departs_from, handout};
pub mod kept; // GUARD_EDIT_OK: 477 T335 - the pool-idle Stop's ranking kept across Stops while no input it reads changes
pub mod queued; // GUARD_EDIT_OK: feature 489 T72 - the run list's tasks queued for a builder, for the status line
pub mod run;
pub(in crate::builder_queue) use run::feature_dir; // GUARD_EDIT_OK: feature 494 T48 - a wait on another feature's task finds its directory
pub mod unpromoted; // GUARD_EDIT_OK: feature 468 T186 - work whose line develop lacks, passed over at start-base develop // GUARD_EDIT_OK: feature 477 T344 - the run list's allow-list and order (make pool-run)

// The record, relative to the clone's top.
pub const FILE: &str = "docs/settings/builder-policy.txt";
// The bugfix class's tag on a task's box, among the bracketed tags after its id (FR-011).
pub const BUGFIX_TAG: &str = "[bugfix]";
// GUARD_EDIT_OK: feature 461 T228 - the blocking class, ranked above every class the record names
// The blocking class's tag (461 T228), read as [`BUGFIX_TAG`] is.
pub const BLOCKING_TAG: &str = "[blocking]";
// GUARD_EDIT_OK: feature 477 T626 - the detection class, ranked first after an owed repair
// The detection class's tag (477 T626): a task closing a gap the session found by hand, read as [`BUGFIX_TAG`] is.
pub const DETECTION_TAG: &str = "[detection]";

// A class of task ranked before every feature's other work.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Class {
    Perf,
    Bugfix,
    // A `[blocking]` box (461 T228): above every class the record names, never a record line.
    Blocking,
    // A `[detection]` box (477 T626): above blocking, first after an owed repair, never a record line.
    Detection,
    // A task of a feature whose form is `first` (491 T01): after blocking, above every class the record names; a form, no class line.
    First,
    // A measurement (477 T649), where the record's first class line names it: after a feature `first` (501 T23), ahead of perf.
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
    // Every task after the showstoppers, ahead of every class and form (491 T01).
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

// GUARD_EDIT_OK: feature 461 T81 - a record with no class line keeps the default classes; `class none` drops them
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
                // GUARD_EDIT_OK: feature 477 T649 - the measurement class, its line the record's first class line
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
        Ok(p) // GUARD_EDIT_OK: feature 461 T81 - the default classes where no class line is given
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

// Is a task a process bugfix (FR-011)? Its line carries [`BUGFIX_TAG`] among the bracketed tags right after its id (`- [ ] T85
// [P] [bugfix] ...`), never one its title only quotes. `title` is the line after the id. By the tag alone: a task building a
// mechanism is never in the class by its subject. The tags are read as `perf`' `PERF_TAG` reads them: each `[...]`,
// a space inside one too, followed by one or more spaces or the line's end.
// GUARD_EDIT_OK: feature 461 T81 - a tag holding a space before [bugfix] no longer ends the scan
#[must_use]
pub fn bugfix(title: &str) -> bool {
    tagged(title, BUGFIX_TAG)
}

// GUARD_EDIT_OK: feature 461 T228 - the blocking tag, read by the bugfix tag's one scan
// Is a task blocking (461 T228)? Its line carries [`BLOCKING_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads.
#[must_use]
pub fn blocking(title: &str) -> bool {
    tagged(title, BLOCKING_TAG)
}

// GUARD_EDIT_OK: feature 461 T248 - a bugfix naming a stopped lane, runner or landing ranks as blocking
// Does a task RANK as blocking (461 T248)? Its line is tagged [`BLOCKING_TAG`], or it is a [`bugfix`] whose line names a stopped
// lane, runner or landing ([`stopped::names_a_stop`]). The ranking's reading; the direct route and the filing hooks read the tag.
#[must_use]
pub fn ranks_blocking(title: &str) -> bool {
    blocking(title) || (bugfix(title) && stopped::names_a_stop(title))
}

// GUARD_EDIT_OK: feature 477 T626 - the detection tag, read by the bugfix tag's one scan
// Is a task a detection (477 T626)? Its line carries [`DETECTION_TAG`] among the bracketed tags after its id, read as [`bugfix`]
// reads: a gap the session found by hand, closed so a tool finds the next one.
#[must_use]
pub fn detection(title: &str) -> bool {
    tagged(title, DETECTION_TAG)
}

// Is a task a measurement (477 T649)? Its line is read as one by [`l7r_lane::builder_brief::measurement`], the reading that briefs it
// KIND=measurement: a `[measurement]` or `[measure]` tag, an opening `measure`, `re-measure` or `trace`, or `measure first`. `title`
// is the line after the id.
#[must_use]
pub fn measurement(title: &str) -> bool {
    l7r_lane::builder_brief::measurement(&format!("- [ ] T {title}")).is_some()
}

// Does `title` carry `mark` (`[word]`) among its leading bracketed tags ([`bugfix`]'s reading)?
// GUARD_EDIT_OK: feature 489 T05 - a moved line's old reference before its tags is passed over, so a moved task keeps its class
// A line's old reference (489 D4), `(moved from 477 T241)` or an earlier move's `(470 T86)`, stands right after the id, before the
// tags: passed over, so a moved task keeps its class.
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
// GUARD_EDIT_OK: feature 461 T105 - a repair ranks by its number, so r2 stands before r10
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    // The lane's repair entry `r<n>`, ranked by its number - its filing order - and never as text, which put r10 before r2 (461
    // T105); an id that is no `r<n>` stands after the numbered ones, by its text.
    Repair(String),
    // A queue entry, by its line.
    Entry(usize),
    // An open task no queue line names, by its place among the feature's boxes: named with the `make builder-brief` that hands it out (461 T178).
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
    // The command that hands it out (`make builder-brief ...`), an unlisted task's too (461 T178).
    pub command: String,
    // The classes its tasks are in.
    pub perf: bool,
    pub bugfix: bool,
    // A `[blocking]` task among them (461 T228): above every class.
    pub blocking: bool,
    // A `[detection]` task among them (477 T626): first after an owed repair, above blocking.
    #[serde(default)]
    pub detection: bool,
    // A measurement among them (477 T649, [`measurement`], or a queue entry briefed KIND=measurement): after blocking, where the
    // record names the class.
    #[serde(default)]
    pub measurement: bool,
    // GUARD_EDIT_OK: feature 461 T220 - the expected benefit a [perf] task's line carries, the largest of its tasks'
    // The expected benefit its tasks' lines carry, the largest ([`benefit::of`]): its rank value ([`benefit::Benefit::milli`]) and
    // as a reader is told it; none where no task carries one.
    pub benefit: Option<(u64, String)>,
}

// The largest benefit of `titles`' lines (461 T220), as [`Work::benefit`] holds it. Over a `dyn` iterator so it is built once,
// not once per caller's iterator type (whose copies a caller with no estimated line leaves unreached, 464 T155).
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
    // share`): the pool-idle block (461 T82's message review).
    pub short: String,
}

// A form's tier within its rank and what it says, with `holds` the trees its feature holds (split from `rank_of` under clippy's
// 100-line bar, 491 T01's fix-up).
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
    // GUARD_EDIT_OK: feature 461 T228 - blocking work ranks 0, before the record's classes, which rank from 1
    // GUARD_EDIT_OK: feature 461 T248 - a perf estimate under the line ranks just after the bugfix class: class slots are doubled
    // (2(i+1) for the record's i-th class) so the odd slot after bugfix's holds it, every other order unmoved
    // GUARD_EDIT_OK: feature 491 T01 - a feature `first` ranks 2, after blocking: the record's classes start at 3 (odd), the slot
    // after bugfix's (even) a perf task under the line; its own perf tasks never under the line
    let first = p.form(&w.key) == Form::First;
    let small = w.perf
        && !first
        && w.benefit
            .as_ref()
            .is_some_and(|(m, _)| benefit::under_line(*m));
    let at = |c: Class| p.classes.iter().position(|x| *x == c);
    // GUARD_EDIT_OK: feature 477 T626 - detection work ranks 1, blocking 2: the record's classes start at 3, so no slot moves
    // 501 T23 (the GM 2026-12-21, 501 request.md 'the default order of the builders' work'): a feature `first` ranks 2, its
    // measurements among its tasks, and a measurement 3 where the record names the class (its first class line), behind it
    // (477 T649 had it ahead); the record's other classes from 4 (even), the slot after bugfix's (odd) a perf task under the line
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
            // the blocking and measurement classes have their own branches above: matched by neither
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
    // GUARD_EDIT_OK: feature 461 T220 - a perf task ranks by its benefit within its class, and says it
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
    // GUARD_EDIT_OK: feature 461 T234 - an owed repair or fix-up of the lane ranks first of all, its task's class kept and said beside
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
            // 0 an owed repair; 1 detection (477 T626); 2 blocking; 3 a feature `first` (491 T01); 4 a measurement (501 T23); 5,
            // 7.. the record's classes, the slot after bugfix's a perf task under the line (461 T248); then no class (461 T234)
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

// GUARD_EDIT_OK: feature 461 T200 - a READY entry whose own command the brief's sizing refuses is set aside, never ranked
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
            // GUARD_EDIT_OK: feature 477 T539 - an entry whose every task is a tick of others is the session's make tick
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
                // 477 T649: a measurement by its line, or an entry briefed KIND=measurement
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
    // blocking, detection and measurement boxes among them (461 T228, 477 T626, T649): the class ranks across every feature, so one no queue line names is named as T313
    // names performance work.
    pub bugfixes: BTreeSet<String>,
    // The Makefile's targets, by which an unlisted task's kind is read ([`l7r_lane::builder_brief::mechanism`]).
    pub known: BTreeSet<String>,
    // The tasks handed in, `<key> <task>`, their box open: owed their tick, their hand-in on origin/main ([`on_main`], 464 T37), or
    // their landing, on staging or develop only (464 T80).
    pub on_main: BTreeSet<String>,
    // GUARD_EDIT_OK: feature 477 T261 - a task a landed hand-in left open, its rest filed and open, waits on that rest
    // The tasks, `<key> <task>`, whose last hand-in on a branch leaves them open with their rest filed as a task still open, each
    // by name ([`on_main::left`], 477 T261): passed over as waiting on that rest, which waits on none of them (489 T31).
    pub left: BTreeMap<String, on_main::Left>,
    // GUARD_EDIT_OK: feature 470 T16 - an open FAITHFUL feature with no queue is put forward at its form
    // The keys of the open features no queue names ([`crate::builder_queue::readings::open_unqueued`]): their boxes are their list.
    pub unqueued: BTreeSet<String>,
    // Why [`Ground::unqueued`] could not be read, where it could not (477 T66): its features then named by this, never as set down.
    pub unqueued_err: Option<String>,
    // The ranking's shared reads, its spec files read once ([`super::Reads::spec`], 472 T13).
    pub reads: &'a super::Reads,
}

// The unlisted open tasks of a feature the policy puts forward (an `all` feature or a floor not met), and a class's unlisted ones:
// open boxes no queue line names, no tree holds and no done ref keeps, each named by the `make builder-brief` that hands it out.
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
    // GUARD_EDIT_OK: feature 477 T344 - a task the run list names is put forward whatever its feature's form or class
    let run: BTreeSet<String> = run::listed(g).into_iter().collect();
    // GUARD_EDIT_OK: feature 461 T81 - an unlisted bugfix of any active feature named with its class, as performance's is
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
        // GUARD_EDIT_OK: feature 461 T94 - an unlisted task that cannot start is no pick: a feature a ruling holds names none, and a task
        // a ruling holds by name, a parked stage's, or one that waits (the set-down hook's own reading) is skipped
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if crate::builder_queue::readings::holds::held(g.clone, &name).is_some() {
            continue;
        }
        // GUARD_EDIT_OK: feature 489 T31 - each hold said by its own name, a left-open task no wait of its rest's
        let holds = blocked::Holds::of(g, &key, &name, &open);
        for (k, (id, title)) in open.iter().enumerate() {
            let is_perf = perf.contains(&format!("{key} {id}"))
                || crate::builder_queue::perf::performance(id, title, &plan);
            let quiet = names.get(key.as_str()).is_some_and(|l| l.contains(id))
                || g.held
                    .iter()
                    .any(|t| t.feature == key && t.tasks.contains(id))
                || g.uncarried.contains(&format!("{key}-{id}"));
            // GUARD_EDIT_OK: feature 470 T68 - an open task dropped here is said, with why
            // GUARD_EDIT_OK: feature 477 T63 - a feature not put forward said by the one condition that holds it back
            let why = if quiet {
                None
            } else if let Some(commit) = halves.get(&(key.as_str(), id.as_str())) {
                // GUARD_EDIT_OK: feature 494 T81 - never offered as a second build half where its commit's ref is gone
                Some(half::why(&key, id, commit))
            } else if !(forward(&key) || classed(&format!("{key} {id}"))) {
                // GUARD_EDIT_OK: feature 477 T66 - set down said only where its log says so, each other cause by its own name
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

// GUARD_EDIT_OK: feature 477 T539 - adding an operation, a tick-only task offered with the session's make tick
// The NOTE a tick-only task's `make tick` carries (477 T539).
pub const TICK_NOTE: &str =
    "<the owed ticks it names, each made first by its make tick line make builder-next lists>";

// GUARD_EDIT_OK: feature 477 T539 - adding an operation, the session's command for a tick-only piece
// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// THE SESSION'S COMMAND FOR A TICK-ONLY PIECE (477 T539, [`l7r_lane::builder_brief::tick_only`]): `make tick` of each of its `tasks`
// in feature `key`, never a `make builder-brief` - a pool tree may not tick (486 T03), and the lane's runner takes only a brief
// (`run::runners`, the lane crate's `dispatch::run::listed`), so the session's offer names it. WHY: on 2026-12-14 the run list
// handed 486 T13, the owed ticks of hand-ins made before 486 T05, to a builder, which ticked them inside its hand-in by `ALSO=`.
fn tick_command(key: &str, tasks: &[String]) -> String {
    tasks
        .iter()
        .map(|t| format!("make tick F={key} T={t} NOTE=\"{TICK_NOTE}\""))
        .collect::<Vec<_>>()
        .join(" && ")
}

// One unlisted open task as work, briefed by the kind its line implies (split out of [`unlisted_of`] for its length, 479 T21's
// repair r316).
fn unlisted_work(
    g: &Ground,
    key: &str,
    (k, id, title): (usize, &String, &String),
    is_perf: bool,
) -> Work {
    let line = format!("- [ ] {id} {title}");
    // GUARD_EDIT_OK: feature 461 T237 - a line that implies a measurement is offered KIND=measurement with its MEASURES=, ahead
    // of a mechanism (a measurement first is split off, the sizing rules say)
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
        // GUARD_EDIT_OK: feature 461 T178 - the brief that hands it out, as a READY entry's command is (FR-012's builder
        // tier briefs a task directly; a queue line is written only to quiet one that waits)
        // GUARD_EDIT_OK: feature 477 T539 - a tick-only task's the session's make tick, never a brief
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

// The lane's ready repairs as work, each classed by its own tasks' boxes - the class kept beside it, as it ranks first of all (step 0,
// 461 T234; 490 T66: it ranked by that class and feature no more since).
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

// [`gather`], with the open tasks it dropped and why (470 T68, [`passed`]).
#[must_use]
pub fn gather_passed(p: &Policy, g: &Ground, boards: &[Board]) -> (Vec<Work>, Vec<Passed>) {
    let mut passed = Vec::new();
    let mut out = repairs_of(g);
    out.extend(entries(boards));
    out.extend(unlisted_of(p, g, boards, &mut passed));
    // GUARD_EDIT_OK: feature 470 T27 - every held tree's paths
    held::unclash(&mut out, g.clone, g.reads, g.held, boards, &mut passed);
    // GUARD_EDIT_OK: feature 464 T37 - an entry or unlisted task whose every task is on origin/main is owed its tick, not a builder;
    // a repair stays: the lane's own entry, answered by its own hand-in
    // GUARD_EDIT_OK: feature 464 T80 - and one whose every task is handed in onto staging or develop is owed its landing
    // GUARD_EDIT_OK: feature 477 T203 - since 477 T198 one on develop is owed its tick, one on staging alone its promotion
    let done = |w: &Work| {
        w.tasks
            .iter()
            .all(|t| g.on_main.contains(&format!("{} {t}", w.key)))
    };
    out.retain(|w| matches!(w.source, Source::Repair(_)) || !done(w));
    // GUARD_EDIT_OK: feature 477 T261 - a piece with a task its landed hand-in left open, its rest filed and open, waits on the
    // rest, said with why; a repair stays, as above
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
    // GUARD_EDIT_OK: feature 477 T18 - the held trees passed in, so a SCHED_OK pass on an owed repair ends once it holds a tree
    passed::held_over(&mut out, g.clone, g.reads, g.held, &mut passed); // GUARD_EDIT_OK: feature 468 T130 - make pool-hold's tasks passed over
    unpromoted::held_back(&mut out, g, &mut passed); // GUARD_EDIT_OK: feature 468 T186 - a line its tree's start lacks
    fix_wait::held_back(&mut out, g, &mut passed); // GUARD_EDIT_OK: feature 477 T643 - a task waiting on its feature's tooling fix
    closing::held_back(&mut out, g, &mut passed);
    early::held_back(&mut out, g, &mut passed); // GUARD_EDIT_OK: feature 499 T73 - a task its builder found too early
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
    // GUARD_EDIT_OK: feature 461 T82 - the boards and held trees the ranking was read from, so a handout path says each entry's flag and
    // what it passed over, and asks a departure, with no second read
    // The queues read, in name order.
    pub boards: Vec<Board>,
    // The trees held when it was read.
    pub held: Vec<Tree>,
    // The tasks passed over as owed their tick, their hand-in already on origin/main (464 T37) or develop (477 T203), or owed their
    // promotion, on staging only (464 T80, [`on_main::Owed::promotion`]), in each feature's `tasks.md` order.
    pub owed: Vec<on_main::Owed>,
    // The READY entries set aside, their own brief refused by the sizing rule (461 T200, [`set_aside`]).
    pub oversized: Vec<Unsized>,
    // The open tasks the ranking would offer but for one reason, with why (470 T68, [`passed`]).
    pub passed: Vec<Passed>,
    // The lane's repairs as offered when it was read: a handout path says them with no second read (472 T31, 7 git starts).
    pub offered: super::repairs::Offer,
    // Every spec file read, by its path in the clone, which [`asked`] reads before the file (472 T31).
    pub specs: BTreeMap<PathBuf, String>,
    // GUARD_EDIT_OK: feature 477 T344 - the run list standing when the ranking was read, and what is left of it
    // The run list standing when it was read, with what is left of it (477 T344, [`run`]); none where none stands.
    #[serde(default)]
    pub run: Option<run::State>,
    // The tasks `make prioritize` ranks with no run standing, not ticked, each with its place (501 T62, [`run::priority_over`]).
    #[serde(default)]
    pub priority: Vec<(usize, String)>,
}

#[cfg(test)]
mod tests;
