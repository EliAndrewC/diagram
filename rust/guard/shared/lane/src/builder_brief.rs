// THE BUILDER BRIEF'S MARKER (feature 451 T334; the GM, 2026-11-26: "is this also part of our checklist-based process for kicking
// off and managing builders? Or do we not have such a checklist? ... I just want to make sure that we're putting the instructions in
// the right place"). The standing part of a builder's brief is printed by `make builder-brief`
// (`rust/gate/crates/task_brief/src/builder_brief.rs`), which sizes the brief and takes the pool tree, and its first line is this marker:
//
// `BUILDER-BRIEF <feature> <task> KIND=<kind> JOBS=<n> TREE=<path>`
//
// The guard (`rust/guard/session/src/guards/builder_brief_hooks.rs`) reads it back from a builder's dispatch. One format, written and read
// here, so the command and the guard cannot drift. WHY a line of its own: a brief that MENTIONS the marker in a sentence (this
// task's own brief did) carries no block.
// GUARD_EDIT_OK: feature 451 T334 - a new operation, the builder brief's marker, which the gate writes and the new guard reads

pub mod live;
mod scratch;

pub use scratch::scratch;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// The marker line's first word.
pub const MARKER: &str = "BUILDER-BRIEF";
// The kinds of builder a brief is made for.
pub const KINDS: [&str; 5] = ["fix", "measurement", "build-half", "closing-half", FIXUP];
// The kind of a red batch's ONE fix-up builder (feature 461 T155; US4, FR-004 as amended 2026-11-28): briefed only for the lane's
// `fixup` repair entry (`make builder-brief ... KIND=fixup REPAIR=r<n>`), its tree handed out at the batch as carried
// (`refs/l7r/batch/<id>`), its hand-in one commit moved onto that ref. No line of a queue names it (`builder_queue::KINDS`).
pub const FIXUP: &str = "fixup";
// The most jobs one brief holds (`scripts/container/builder-brief.md`, SIZING: a GUESS knob set where the measured hand-off rate
// steps up - 52% at four or more jobs against 16-22% at one to three, 97 builders, 2026-11-24/25).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
pub const JOBS_MAX: usize = 3;
// The most THINGS one measurement brief measures. GUESS: 451 T315's "one job" measured seven crates and priced eight levers and
// ended at 308k of context; no brief was ever sized by this count, so the bound is set under the smaller of the two and is a knob
// to move on the first measurement builders it sizes (`docs/process/audits/builder-brief-command.md`).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
pub const MEASURES_MAX: usize = 6;

// GUARD_EDIT_OK: feature 461 T200 - the brief's sizing of its own words, one rule the brief and the scheduling policy's ranking share
// What the brief's sizing refuses in a command's own words (461 T200): its JOBS outside 1 to [`JOBS_MAX`], or a measurement with no
// count of things measured or more than [`MEASURES_MAX`]. `make builder-brief` refuses by it, and the scheduling policy sets aside
// a READY entry whose command it refuses, so the pick is never a brief the sizing turns away (461 T162 stood first for 2 h 07 min
// on 2026-11-29 while its brief was refused, 22 briefs escaping it on `SCHED_OK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oversize {
    // JOBS=0, or past [`JOBS_MAX`].
    Jobs(usize),
    // A measurement with no MEASURES= count.
    Unmeasured,
    // A measurement past [`MEASURES_MAX`].
    Measures(usize),
}

impl Oversize {
    // The refusal's reason in one clause, as the ranking sets an entry aside with it.
    #[must_use]
    pub fn said(self) -> String {
        match self {
            Self::Jobs(0) => format!("JOBS is a count from 1 to {JOBS_MAX}"),
            Self::Jobs(n) => format!("JOBS={n}: a brief holds at most {JOBS_MAX} jobs"),
            Self::Unmeasured => "a measurement names MEASURES=<the things measured>".to_owned(),
            Self::Measures(n) => {
                format!("MEASURES={n}: a measurement brief measures at most {MEASURES_MAX} things")
            }
        }
    }
}

// GUARD_EDIT_OK: feature 470 T10 - comments only, the week's measured decision not to refuse a measurement of several jobs
// The brief's sizing of `kind`, `jobs` and `measures` as given ([`Oversize`]); none where it is sized.
//
// Don't refuse a measurement of more than one job (470 T10, a week of 906 briefs from the command,
// `docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-12-01/470-t10-brief-sizing-week/`): the week's one measurement of JOBS=2 (461
// T259,T261) was a bundle of two measurements, no build, and a measurement with a build (451 T308's shape) came as `KIND=fix` (451 T355,
// T367; none after 2026-11-27T03:30Z), which such a rule never sees.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
#[must_use]
pub fn oversize(kind: &str, jobs: usize, measures: &str) -> Option<Oversize> {
    if jobs == 0 || jobs > JOBS_MAX {
        return Some(Oversize::Jobs(jobs));
    }
    if kind != "measurement" {
        return None;
    }
    match measures.parse::<usize>() {
        Err(_) => Some(Oversize::Unmeasured),
        Ok(n) if n > MEASURES_MAX => Some(Oversize::Measures(n)),
        Ok(_) => None,
    }
}

// GUARD_EDIT_OK: feature 499 T17 - adding an operation, the brief's refusals only an edit of the task clears told from the rest
// WHAT A REFUSAL NO TIME CLEARS SAYS (499 T17): the words of each `make builder-brief` refusal that stands until the task's line or
// its queue line is edited - its size, a new mechanism briefed as one, its procedure's tag, kind or scope. Every other one (the
// builder count, a live holder, a wait, a departure) can clear by itself. Its own test pins each to the brief's message.
pub const STANDING: [&str; 8] = [
    "JOBS is a count from",
    "a brief holds at most",
    "sized by the THINGS MEASURED",
    "a measurement brief measures at most",
    "line names a new mechanism",
    "which replaces the plan review: brief it",
    "mixes procedures",
    "re-file it ",
];

// Whether the brief's refusal `said` is one no time clears ([`STANDING`]).
#[must_use]
pub fn stands(said: &str) -> bool {
    STANDING.iter().any(|w| said.contains(w))
}

// A brief's marker: the feature (its number) and task it is for, its kind, its jobs and the pool tree it works in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    pub feature: String,
    pub task: String,
    pub kind: String,
    pub jobs: usize,
    pub tree: PathBuf,
}

impl Marker {
    // The marker as the block's first line.
    #[must_use]
    pub fn line(&self) -> String {
        let (feature, task, kind, jobs) = (&self.feature, &self.task, &self.kind, self.jobs);
        let tree = self.tree.display();
        format!("{MARKER} {feature} {task} KIND={kind} JOBS={jobs} TREE={tree}")
    }
}

// One line read as a marker: `BUILDER-BRIEF`, the feature, the task, then `KIND=`, `JOBS=` and `TREE=` in any order.
fn of_line(line: &str) -> Option<Marker> {
    let mut words = line.split_whitespace();
    if words.next() != Some(MARKER) {
        return None;
    }
    let (feature, task) = (words.next()?, words.next()?);
    let rest: Vec<&str> = words.collect();
    let value = |key: &str| rest.iter().find_map(|w| w.strip_prefix(key));
    Some(Marker {
        feature: feature.to_owned(),
        task: task.to_owned(),
        kind: value("KIND=")?.to_owned(),
        jobs: value("JOBS=")?.parse().ok()?,
        tree: PathBuf::from(value("TREE=")?),
    })
}

// The make targets a Makefile defines: each `name:` that opens a line (moved here from the gate's `builder_brief` by 451 T313's
// round 3, so the builders' queue chooses an unlisted task's KIND by this same test, in the gate and in the pool-idle guard).
#[must_use]
pub fn targets(makefile: &str) -> BTreeSet<String> {
    let name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    makefile
        .lines()
        .filter_map(|l| l.split_once(':'))
        .filter(|(head, rest)| !head.is_empty() && head.chars().all(name) && !rest.starts_with('='))
        .map(|(head, _)| head.to_owned())
        .collect()
}

// What in a task's line names a NEW MECHANISM - a command or a guard, which is two builders from the start - or none. Kept simple:
// one of four phrases (`a new command`, `a new guard`, `a guard refuses`, `a PreToolUse check`), or a `make <target>` whose target
// has a hyphen and is no target of the Makefile yet. It MISSES a new command with no hyphen in its name (the hyphen is what tells a
// target from "make sure"), a guard described in other words ("a hook that stops"), a background step measured before and after,
// and a new verb of an existing target; it WRONGLY takes a line that names a target a sibling task has not landed yet.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
#[must_use]
pub fn mechanism(line: &str, known: &BTreeSet<String>) -> Option<String> {
    let lower = line.to_lowercase();
    let phrase = [
        "a new command",
        "a new guard",
        "a guard refuses",
        "a pretooluse check",
    ]
    .into_iter()
    .find(|p| lower.contains(p));
    if let Some(p) = phrase {
        return Some(format!("\"{p}\""));
    }
    named_targets(line)
        .find(|t| !known.contains(*t))
        .map(|t| format!("`make {t}`, no target of the Makefile yet"))
}

// The make targets a task's line names, as [`mechanism`] reads them: each `make <target>` whose target has a hyphen (477 T155
// asks them of `staging`'s Makefile, `builder_queue::policy::unpromoted::Staged`).
pub fn named_targets(line: &str) -> impl Iterator<Item = &str> {
    let name = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    line.split("make ")
        .skip(1)
        .map(move |rest| {
            first_target(rest)
                .split(|c: char| !name(c))
                .next()
                .unwrap_or("")
        })
        .filter(|t| t.contains('-'))
}

// GUARD_EDIT_OK: feature 461 T237 - an unlisted task's line read for a measurement, so the policy's pick names KIND=measurement
// THE THINGS A TASK'S LINE MEASURES, where the line implies a measurement, or none (461 T237: 461 T162, `[perf] trace the builds
// ...`, was offered `KIND=fix`, and the session's `KIND=measurement` with no `MEASURES=` was refused, 2026-11-29). A measurement is
// a `[measure]` or `[measurement]` tag (477 T649), an opening verb - `measure`, `re-measure` or `trace`, the first word past the id's tags and parentheses - or
// `first measure` / `measure first` anywhere. Kept simple, as [`mechanism`] is: a line citing a measurement (`measured by`) or
// quoting one is none. The THINGS are the question words of the line (`which`, `whether`, `what`, `how`), at least one: a GUESS
// the session recounts where it knows better (T162's three questions were briefed `MEASURES=4`).
#[must_use]
pub fn measurement(line: &str) -> Option<usize> {
    // GUARD_EDIT_OK: feature 477 T539 - the walk past the tags shared with tick_only, the reading unchanged
    let (tags, rest) = past_tags(line)?;
    // GUARD_EDIT_OK: feature 477 T649 - `[measurement]` read too, the scheduling policy's measurement class tag
    let tagged = tags.iter().any(|t| {
        t.eq_ignore_ascii_case("[measure]")
            || t.eq_ignore_ascii_case(l7r_base::names::MEASUREMENT_TAG)
    });
    let word = |w: &str| {
        w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .to_lowercase()
    };
    let opening = rest.split_whitespace().next().map(word).unwrap_or_default();
    let lower = line.to_lowercase();
    let first = lower.contains("first measure") || lower.contains("measure first");
    if !(tagged || first || ["measure", "re-measure", "trace"].contains(&opening.as_str())) {
        return None;
    }
    let asks = rest
        .split_whitespace()
        .map(word)
        .filter(|w| ["which", "whether", "what", "how"].contains(&w.as_str()))
        .count();
    Some(asks.max(1))
}

// GUARD_EDIT_OK: feature 477 T539 - adding an operation, a task's line read as a tick of other tasks (the session's)
// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// Whether a task's line is a TICK OF OTHER TASKS (477 T539): its work is `make tick`, which a pool tree may not make (486 T03), so
// the session makes it. Kept simple, as [`measurement`] is: a `[tick]` tag, the opening verb `tick` (the first word past the id's
// tags and parentheses), or `owed ticks` anywhere - 486 T13's "the owed ticks of hand-ins made before T05". It MISSES a tick task
// worded otherwise ("close 477 T421's box"), and a line naming `make tick` as the thing it changes is none.
#[must_use]
pub fn tick_only(line: &str) -> bool {
    // GUARD_EDIT_OK: feature 477 T539 - adding an operation, the tick-only reading
    if line.to_lowercase().contains("owed ticks") {
        return true;
    }
    let Some((tags, rest)) = past_tags(line) else {
        return false;
    };
    tags.iter().any(|t| t.eq_ignore_ascii_case("[tick]"))
        || rest
            .split_whitespace()
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("tick"))
}

// A task's line past its box, its id and the tags and parentheses after it: those tags and the rest; none where a tag is left open.
fn past_tags(line: &str) -> Option<(Vec<&str>, &str)> {
    let body = line.trim_start_matches(|c: char| c == '-' || c.is_whitespace());
    let body = body
        .strip_prefix("[ ]")
        .or_else(|| body.strip_prefix("[x]"))
        .unwrap_or(body);
    let mut rest = body.trim_start();
    if rest.starts_with('T') {
        rest = rest.split_once(' ').map_or("", |(_, r)| r);
    }
    let mut tags = Vec::new();
    loop {
        rest = rest.trim_start();
        let close = match rest.chars().next() {
            Some('[') => ']',
            Some('(') => ')',
            _ => return Some((tags, rest)),
        };
        let end = rest.find(close)?;
        tags.push(rest.get(..=end)?);
        rest = rest.get(end + 1..)?;
    }
}

// The make flags whose argument is the next word (GNU make's manual, "Summary of Options": `-C dir`, `-f file`, `-I dir`, `-o file`,
// `-W file` and their long forms); a flag spelled with its argument attached (`-Crust`, `--directory=rust`) is one word.
const FLAG_ARGS: [&str; 13] = [
    "-C",
    "-f",
    "-I",
    "-o",
    "-W",
    "--directory",
    "--file",
    "--makefile",
    "--include-dir",
    "--old-file",
    "--assume-old",
    "--what-if",
    "--new-file",
];

// The first word after `make ` that is no flag nor a flag's argument: `-C <tree> task-unstart` is `task-unstart`, never `-`
// (451 T431: T369's and T437's lines were refused as a new mechanism `make -`); '' where none is.
fn first_target(rest: &str) -> &str {
    let mut words = rest.split_whitespace();
    while let Some(w) = words.next() {
        if !w.starts_with('-') {
            return w;
        }
        if FLAG_ARGS.contains(&w) {
            words.next();
        }
    }
    ""
}

// THE BUILDER'S DEFINED AGENT (470 T103; the GM 2026-12-04: "I thought we were setting it for this specific reason, so we could
// tightly control how much got loaded into each subagent"): `.claude/agents/builder.md`, which carries `omitClaudeMd: true` so a
// builder no longer loads both CLAUDE.md files. A builder's dispatch names it (`subagent_type`), and the lane's headless builder
// starts on it (`claude -p --agent builder`). Every guard that tells a builder from a defined check by its agent file asks
// [`defined_check`], so this one file never turns a builder into a check.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.builder_agent
pub const AGENT: &str = "builder";

// Whether `kind` is a defined CHECK in `tree`: its `.claude/agents/<kind>.md` exists and it is not [`AGENT`], which is a builder
// whatever its file. `kind` is a plain name (the caller has screened it).
#[must_use]
pub fn defined_check(tree: &Path, kind: &str) -> bool {
    kind != AGENT
        && tree
            .join(".claude/agents")
            .join(format!("{kind}.md"))
            .is_file()
}

// The first words of the block's STOP POINT line, which every kind's block holds (`rust/gate/crates/task_brief/src/builder_brief.rs`).
pub const STOP: &str = "STOP POINT";

// Whether `prompt` holds a line opening [`STOP`] - a builder's brief, as `context_cap_hooks/split.rs` knows a code builder and
// `builder_brief_hooks` a brief written by hand (451 T353). Measured over the coordinating sessions' 977 dispatches of
// 2026-11-20..27: 145 carried such a line, every one an ad-hoc builder's.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.builders_only
#[must_use]
pub fn stop_point(prompt: &str) -> bool {
    prompt.lines().any(|l| l.trim_start().starts_with(STOP))
}

// The first marker `prompt` holds on a line of its own; none where it only mentions one, or the line is not a whole marker.
#[must_use]
pub fn parse(prompt: &str) -> Option<Marker> {
    prompt.lines().find_map(of_line)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 470 T103: the builder's own agent file makes no check of it; another agent file does, and no file none.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
    #[test]
    fn the_builder_agent_is_no_defined_check() {
        let dir = std::env::temp_dir().join(format!("l7r-470-t103-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".claude/agents")).unwrap();
        for name in ["builder", "spec-fidelity"] {
            std::fs::write(dir.join(format!(".claude/agents/{name}.md")), "---\n").unwrap();
        }
        assert!(!defined_check(&dir, AGENT));
        assert!(defined_check(&dir, "spec-fidelity"));
        assert!(!defined_check(&dir, "general-purpose"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // 499 T73: a refusal an edit alone clears stands; one a wait clears does not.
    #[test]
    fn a_refusal_only_an_edit_clears_is_one_that_stands() {
        assert!(stands(
            "builder-brief: refused - a brief holds at most 4 tasks"
        ));
        assert!(!stands(
            "builder-brief: refused - every builder's place is taken"
        ));
    }

    // Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
    #[test]
    fn a_marker_round_trips_and_a_mention_is_none() {
        let m = Marker {
            feature: "451".to_owned(),
            task: "T334".to_owned(),
            kind: "build-half".to_owned(),
            jobs: 2,
            tree: PathBuf::from("/c/x-t271"),
        };
        let line = m.line();
        let want = "BUILDER-BRIEF 451 T334 KIND=build-half JOBS=2 TREE=/c/x-t271";
        assert_eq!(line, want);
        let brief = format!("the task\n  {line}\nBlocks: none\n");
        assert_eq!(parse(&brief), Some(m));
        assert!(
            stop_point("x\n  STOP POINT (fix): red-first") && !stop_point("its STOP POINT line")
        );
        // a sentence naming the marker, and a line short of a field, are no marker
        for text in [
            "a first line marker `BUILDER-BRIEF <feature> <task> KIND=<kind> JOBS=<n> TREE=<path>`",
            "BUILDER-BRIEF",
            "BUILDER-BRIEF 451",
            "BUILDER-BRIEF 451 T1 KIND=fix TREE=/c/x",
            "BUILDER-BRIEF 451 T1 JOBS=1 TREE=/c/x",
            "BUILDER-BRIEF 451 T1 KIND=fix JOBS=1",
            "BUILDER-BRIEF 451 T1 KIND=fix JOBS=many TREE=/c/x",
            "",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }

    // Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
    #[test]
    fn a_task_s_line_names_a_new_mechanism_by_a_phrase_or_an_unknown_target() {
        let known: BTreeSet<String> = targets("X := 1\nA:=2\nbuilder-tree: export D := 1\nbuilder-tree:\n\t@echo a: b\nland:\n: odd\n# a note: x\n");
        assert_eq!(
            known.into_iter().collect::<Vec<_>>(),
            ["builder-tree", "land"]
        );
        let known = targets("builder-tree:\nland:\n");
        for (line, what) in [
            ("- [ ] T1 Build: make builder-brief T=<task> prints the block", Some("`make builder-brief`, no target of the Makefile yet")),
            ("- [ ] T1 and A PreToolUse check on the Agent tool", Some("\"a pretooluse check\"")),
            ("- [ ] T1 a guard refuses git worktree add", Some("\"a guard refuses\"")),
            ("- [ ] T1 a new command for the pool", Some("\"a new command\"")),
            ("- [ ] T1 a new guard on rm", Some("\"a new guard\"")),
            // what it misses, and what is no mechanism
            ("- [ ] T1 make builder-tree hands out a cold tree; I want to make sure it does not, and make land frees it", None),
            ("- [ ] T1 a hook that stops a hand dispatch; make newtarget prints it; make ", None),
            ("- [ ] T1 the guard misreads a quoted path", None),
        ] {
            assert_eq!(mechanism(line, &known).as_deref(), what, "{line}");
        }
    }

    // GUARD_EDIT_OK: feature 461 T237 - an unlisted task's line read for a measurement, so the pick names KIND=measurement MEASURES=
    // 461 T237: 461 T162's line opened `[perf] trace the builds` and was offered KIND=fix, 2026-11-29.
    #[test]
    fn a_task_s_line_implies_a_measurement_by_its_opening_verb_its_tag_or_measure_first() {
        for (line, things) in [
            ("- [ ] T162 [perf] trace the builds the slots do not bound: which builds ran (a prewarm, a rebuild), whether each takes a slot, and what a fifth tree's handouts add", Some(3)),
            ("- [ ] T503 (451 T503) measure the plan bytes builders read", Some(1)),
            ("- [ ] T02 Re-measure the inventory on 137's landing commit", Some(1)),
            ("- [ ] T606 [measure] T574's hit rate over real batches: which binaries and how many", Some(2)),
            ("- [ ] T1 [perf] [benefit: 0.2 min/day, GUESS] (waits: T2) trace it", Some(1)),
            ("- [ ] T342 [perf] a builder's test run: FIRST measure a filtered run beside two builders", Some(1)),
            // a fix whose line cites a measurement, quotes one, or names the verb later, is no measurement
            ("- [ ] T200 [bugfix] the pick can be refused: measured by 461 T83, which counted 22 briefs", None),
            ("- [ ] T237 [bugfix] refused 'a measurement is sized by the THINGS MEASURED', KIND=measurement MEASURES=4", None),
            ("- [ ] T266 HTML comments count toward a cap: measure what the cap protects", None),
            ("- [ ] T1 [perf] (unclosed trace", None),
            ("- [ ] T1", None),
            // a ticked box reads as an open one
            ("- [x] T503 measure the plan bytes", Some(1)),
        ] {
            assert_eq!(measurement(line), things, "{line}");
        }
    }

    // 451 T431: a make FLAG is no target - T369's line (`make -C <tree> task-unstart`, read as `make -`) and T437's were refused as
    // a new mechanism and passed only by `SIZING_OK`, 2026-11-27.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
    #[test]
    fn a_make_flag_is_no_new_target() {
        let known = targets("task-start:\ntask-unstart:\ntask-withdraw:\n");
        for (line, what) in [
            ("- [ ] T369 a task started in a second tree; make task-start refuses a task another tree's mark names, with the make -C <tree> task-unstart to run there", None),
            ("- [ ] T437 make task-unstart refuses it with a make -C <tree> that cannot run, make task-withdraw refuses the task as started", None),
            ("- [ ] T1 make -j4 land and make --no-print-directory x; make - alone", None),
            // ...and a new target behind a flag is still read: past a flag's argument (`-C <dir>`, `-f <file>`), past a bare flag
            ("- [ ] T1 make -C <tree> new-thing prints it", Some("`make new-thing`, no target of the Makefile yet")),
            ("- [ ] T1 make --directory rust -f x.mk -j4 task-start, then make -s 2-up", Some("`make 2-up`, no target of the Makefile yet")),
            ("- [ ] T1 make -C", None),
            ("- [ ] T1 make new-thing prints it", Some("`make new-thing`, no target of the Makefile yet")),
        ] {
            assert_eq!(mechanism(line, &known).as_deref(), what, "{line}");
        }
    }

    // 461 T200: the brief's sizing of its own words, each refusal's reason in one clause.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
    #[test]
    fn a_brief_is_refused_by_its_jobs_or_a_measurement_by_its_count_of_things() {
        let said = |kind, jobs, measures| oversize(kind, jobs, measures).map(Oversize::said);
        let want = |s: &str| Some(s.to_owned());
        assert_eq!(said("fix", 3, ""), None);
        assert_eq!(said("measurement", 1, "6"), None);
        assert_eq!(said("fix", 0, ""), want("JOBS is a count from 1 to 3"));
        let jobs = "JOBS=4: a brief holds at most 3 jobs";
        assert_eq!(said("measurement", 4, "1"), want(jobs));
        let none = "a measurement names MEASURES=<the things measured>";
        assert_eq!(said("measurement", 1, ""), want(none));
        let many = "MEASURES=7: a measurement brief measures at most 6 things";
        assert_eq!(said("measurement", 1, "7"), want(many));
    }

    // 477 T539: a tick of other tasks by its tag, its opening verb or the words `owed ticks`.
    #[test]
    fn a_tick_of_other_tasks_is_read_by_its_tag_its_verb_or_owed_ticks() {
        for tick in [
            "- [ ] T13 the owed ticks of hand-ins made before T05",
            "- [ ] T14 [Tick] close these",
            "- [ ] T15 [docs] (486) tick T3 and T4",
        ] {
            assert!(tick_only(tick), "{tick}");
        }
        for none in [
            "- [ ] T16 `make tick` refuses a stub",
            "- [ ] T17 [unclosed tick",
            "- [ ] T18 [docs]",
        ] {
            assert!(!tick_only(none), "{none}");
        }
    }
}
