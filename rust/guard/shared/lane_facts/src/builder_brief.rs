// The marker of a builder's brief. `make builder-brief` (`rust/gate/crates/task_brief/src/builder_brief.rs`) sizes the brief, takes the
// pool tree and prints the brief's standing part, whose first line is this marker:
//
// `BUILDER-BRIEF <feature> <task> KIND=<kind> JOBS=<n> TREE=<path>`
//
// The guard (`rust/guard/session/src/guards/builder_brief_hooks.rs`) reads it back from a builder's dispatch. It is written and read here,
// in one format, so that the command and the guard cannot drift apart. It has a line of its own because a brief may mention the marker in a
// sentence, and such a brief carries no block.

pub mod live;
mod scratch;

pub use scratch::{large_scratch, large_scratch_home, large_scratch_homes, scratch, scratch_build};

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// The marker line's first word.
pub const MARKER: &str = "BUILDER-BRIEF";
// The kinds of builder a brief is made for.
pub const KINDS: [&str; 5] = ["fix", "measurement", "build-half", "closing-half", FIXUP];
// The kind of the one builder that mends a red batch. It is briefed only for the lane's `fixup` repair entry (`make builder-brief ...
// KIND=fixup REPAIR=r<n>`). Its tree is handed out at the batch as carried (`refs/karo/batch/<id>`), and its hand-in is one commit moved
// onto that ref.
pub const FIXUP: &str = "fixup";
// The most jobs one brief holds (`docs/instructions/builder-brief.md`, SIZING). GUESS: set where the measured rate of builders that hand
// off unfinished steps up, 52% at four or more jobs against 16 to 22% at one to three. The default of the setting `brief-jobs`
// (`knobs::jobs_max_at`).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
pub const JOBS_MAX: usize = 3;
// The most things one measurement brief measures. GUESS: one job that measured seven crates and priced eight levers ran past the context
// cap, so the bound is set under the smaller of the two; a knob to move on what the measurement builders it sizes show
// (`docs/process/audits/builder-brief-command.md`).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
pub const MEASURES_MAX: usize = 6;

// What the brief's sizing refuses in a command's own words: a JOBS outside 1 to the most a brief holds, or a measurement with no count of things
// measured or more than [`MEASURES_MAX`]. `make builder-brief` refuses by it, and the scheduling policy sets aside a ready entry whose
// command it refuses. Without that one rule the policy's first pick could be a task whose brief is always refused, and every other brief
// would need `SCHED_OK` to pass it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oversize {
    // JOBS=0, or past the most a brief holds: the jobs, then that most.
    Jobs(usize, usize),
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
            Self::Jobs(0, most) => format!("JOBS is a count from 1 to {most}"),
            Self::Jobs(n, most) => format!("JOBS={n}: a brief holds at most {most} jobs"),
            Self::Unmeasured => "a measurement names MEASURES=<the things measured>".to_owned(),
            Self::Measures(n) => {
                format!("MEASURES={n}: a measurement brief measures at most {MEASURES_MAX} things")
            }
        }
    }
}

// The brief's sizing of `kind`, `jobs` and `measures` as given ([`Oversize`]), `most` the jobs a brief holds; none where the brief is within the bounds.
//
// Don't refuse a measurement of more than one job: in a week of briefs the one such was two measurements and no build, and a measurement
// with a build came as `KIND=fix`, which such a rule never sees
// (`docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-12-01/470-t10-brief-sizing-week/`).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
#[must_use]
pub fn oversize(kind: &str, jobs: usize, measures: &str, most: usize) -> Option<Oversize> {
    if jobs == 0 || jobs > most {
        return Some(Oversize::Jobs(jobs, most));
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

// The words of each `make builder-brief` refusal that stands until the task's line is edited: its size, a new mechanism
// briefed as one, its procedure's tag, kind or scope, a task that only ticks others. Every other refusal (the builder count, a live holder, a wait, a departure) can clear
// by itself. The brief's own tests (`rust/gate/crates/task_brief/src/builder_brief/tests.rs`) hold these words to its messages.
pub const STANDING: [&str; 9] = [
    "JOBS is a count from",
    "a brief holds at most",
    "sized by the THINGS MEASURED",
    "a measurement brief measures at most",
    "line names a new mechanism",
    "which replaces the plan review: brief it",
    "mixes procedures",
    "re-file it ",
    "only ticks other tasks",
];

// Whether the brief's refusal `said` is one no time clears ([`STANDING`]).
#[must_use]
pub fn stands(said: &str) -> bool {
    STANDING.iter().any(|w| said.contains(w))
}

// What the brief says of a task already closed.
pub const TICKED: &str = "is ticked: its work has landed";

// Whether the brief's refusal `said` is of its task alone, so that another task may be briefed at once: one no time clears, or a task
// already closed. Every other refusal may be of the pool (no tree, no room, handouts paused), which the next brief would meet too.
#[must_use]
pub fn of_its_task(said: &str) -> bool {
    stands(said) || said.contains(TICKED)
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

// The make targets a Makefile defines: each `name:` that opens a line. It is here so that the queue chooses an unlisted task's kind by the
// same test in the gate and in the guard for an idle pool.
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

// What in a task's line names a new mechanism, a command or a guard, which is two builders from the start; none where nothing does. Kept
// simple: one of four phrases (`a new command`, `a new guard`, `a guard refuses`, `a PreToolUse check`), or a `make <target>` whose target
// has a hyphen and is no target of the Makefile yet. It misses a new command with no hyphen in its name (the hyphen is what tells a target
// from "make sure"), a guard described in other words ("a hook that stops"), a background step measured before and after, and a new verb of
// an existing target. It wrongly takes a line that names a target another task has not landed yet.
// A line whose kind tag is `docs` names none, whatever its words: a document builds no command, and one that corrects a page names the
// commands the page got wrong. Read as mechanisms, 524 T20 and T23 were each briefed as a build half with nothing left to close.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
#[must_use]
pub fn mechanism(line: &str, known: &BTreeSet<String>) -> Option<String> {
    if matches!(karo_os::change_kind::of(line), Some(Ok(t)) if t.kind.word == "docs") {
        return None;
    }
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

// The make targets a task's line names, as [`mechanism`] reads them: each `make <target>` whose target has a hyphen.
// `builder_queue::policy::unpromoted::Staged` asks them of `staging`'s Makefile.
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

// How many things a task's line measures, where the line implies a measurement; none where it does not. It lets the scheduling policy offer
// such a task as `KIND=measurement` with its `MEASURES=`, without which the brief is refused. A measurement is a `[measure]` or
// `[measurement]` tag, an opening verb (`measure`, `re-measure` or `trace`, the first word past the id's tags and parentheses), or `first
// measure` / `measure first` anywhere in a line with no kind tag. Kept simple, as [`mechanism`] is: a line that cites a measurement (`measured by`) or quotes one is
// none. The count is that of the question words in the line (`which`, `whether`, `what`, `how`), at least one: a GUESS that the session
// corrects where it knows better.
// A kind tag settles those two words: a fix's steps hold them as readily, and read as a measurement the fix went to a light tree, which
// compiles nothing. It does not settle the opening verb, since a measurement carries the kind of the change it leads to: a line tagged
// `local` or `speed` that opens on `measure` is one.
#[must_use]
pub fn measurement(line: &str) -> Option<usize> {
    let (tags, rest) = past_tags(line)?;
    let tagged = tags.iter().any(|t| {
        t.eq_ignore_ascii_case("[measure]")
            || t.eq_ignore_ascii_case(karo_text::names::MEASUREMENT_TAG)
    });
    let word = |w: &str| {
        w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .to_lowercase()
    };
    let opening = rest.split_whitespace().next().map(word).unwrap_or_default();
    let lower = line.to_lowercase();
    let first = karo_os::change_kind::of(line).is_none()
        && (lower.contains("first measure") || lower.contains("measure first"));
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

// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// Whether a task's line is a tick of other tasks: its work is `make tick`, which a pool tree may not run, so the session does it. Kept
// simple, as [`measurement`] is: a `[tick]` tag, the opening verb `tick` (the first word past the id's tags and parentheses), or `owed
// ticks` anywhere. It misses a tick task worded otherwise ("close T421's box"), and a line naming `make tick` as the thing it changes is
// none.
#[must_use]
pub fn tick_only(line: &str) -> bool {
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
    if rest.starts_with(['T', 'S']) {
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

// The first word after `make ` that is no flag nor a flag's argument: `-C <tree> task-unstart` gives `task-unstart`, not `-C`, which would
// read as a new target. '' where none is.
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

// The builder's defined agent, `.claude/agents/builder.md`. It carries `omitClaudeMd: true`, so that what a builder loads at its launch is
// chosen in that file and not taken from both `CLAUDE.md` files. A builder's dispatch names it (`subagent_type`), and the lane's headless
// builder starts on it (`claude -p --agent builder`). Every guard that tells a builder from a defined check by its agent file asks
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

// Whether `prompt` holds a line opening [`STOP`]. That marks a builder's brief: `context_cap_hooks/split.rs` knows a builder of code by it,
// and `builder_brief_hooks` a brief written by hand. Measured over a week of the coordinating sessions' dispatches, every prompt with such
// a line was a builder's.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.builders_only
#[must_use]
pub fn stop_point(prompt: &str) -> bool {
    prompt.lines().any(|l| l.trim_start().starts_with(STOP))
}

// Whether `prompt` is the claims round's dispatch, by its opening words. It names a builder's tree in order to read it, and may quote that
// builder's brief, so it is no builder's own.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.builders_only
#[must_use]
pub fn claims_round(prompt: &str) -> bool {
    prompt.trim_start().starts_with("Run the claims round")
}

// The first marker `prompt` holds on a line of its own; none where it only mentions one, the line is not a whole marker, or the prompt is
// a claims round's, whose marker is a quoted one. That last is ruled out here so that no reader takes the round for the builder it quotes.
#[must_use]
pub fn parse(prompt: &str) -> Option<Marker> {
    if claims_round(prompt) {
        return None;
    }
    prompt.lines().find_map(of_line)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The builder's own agent file makes no check of it; another agent file does, and no file is none.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
    #[test]
    fn the_builder_agent_is_no_defined_check() {
        let dir = std::env::temp_dir().join(format!("karo-470-t103-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".claude/agents")).unwrap();
        for name in ["builder", "spec-fidelity"] {
            std::fs::write(dir.join(format!(".claude/agents/{name}.md")), "---\n").unwrap();
        }
        assert!(!defined_check(&dir, AGENT));
        assert!(defined_check(&dir, "spec-fidelity"));
        assert!(!defined_check(&dir, "general-purpose"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // A refusal that only an edit clears stands; one that a wait clears does not.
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

    // Would catch a claims round read as the builder whose brief it quotes, and a builder's brief losing its marker for naming the
    // round below its first line.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
    #[test]
    fn a_marker_a_claims_round_quotes_is_no_marker_of_its_own() {
        let line = "BUILDER-BRIEF 451 T334 KIND=fix JOBS=1 TREE=/c/x";
        let round = format!("\n  Run the claims round for feature 451 T334.\n{line}\n");
        assert!(claims_round(&round));
        assert_eq!(parse(&round), None);
        let builder = format!("{line}\nRun the claims round: not yours.");
        assert!(!claims_round(&builder));
        assert_eq!(parse(&builder).unwrap().task, "T334");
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
            // the kind tag settles the two words, whatever the kind, and neither the opening verb nor the measurement's own tag
            ("- [ ] T47 [kind: speed/tooling] a check outlives its call. Measure first how long each waits", None),
            ("- [ ] T616 [kind: local/tooling] commits outnumber hand-ins: measure first whether they cost anything", None),
            ("- [ ] T704 [kind: structural/tooling] split the crate; first measure its peak", None),
            ("- [ ] T98 [kind: local/tooling] measure why builders meet the cap", Some(1)),
            ("- [ ] T99 [measurement] [kind: speed/tooling] the waits, by which tree", Some(1)),
            // a ticked box reads as an open one
            ("- [x] T503 measure the plan bytes", Some(1)),
        ] {
            assert_eq!(measurement(line), things, "{line}");
        }
    }

    // A make flag is no target: a line that names `make -C <tree> task-unstart` names no new mechanism.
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

    // A documents-only task is briefed whole though its line names a target the Makefile lacks or a mechanism's words; the same line of
    // another kind, or of none, is still two builders.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
    #[test]
    fn a_documents_only_line_names_no_mechanism() {
        let known = targets("task-start:\n");
        for words in [
            "question 5 still instructs `make perf-ab` in the present tense",
            "the page says a guard refuses a wider run",
        ] {
            let line = |tag: &str| format!("- [ ] T20 {tag}{words}");
            for docs in ["[kind: docs/tooling] ", "[kind: docs/map] "] {
                assert_eq!(mechanism(&line(docs), &known), None, "{docs}{words}");
            }
            for other in ["[kind: local/tooling] ", ""] {
                assert!(mechanism(&line(other), &known).is_some(), "{other}{words}");
            }
        }
    }

    // The brief's sizing of its own words, each refusal's reason in one clause.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
    #[test]
    fn a_brief_is_refused_by_its_jobs_or_a_measurement_by_its_count_of_things() {
        let said = |kind, jobs, measures| {
            oversize(kind, jobs, measures, super::JOBS_MAX).map(Oversize::said)
        };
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

    // A tick of other tasks is known by its tag, its opening verb or the words `owed ticks`.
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
