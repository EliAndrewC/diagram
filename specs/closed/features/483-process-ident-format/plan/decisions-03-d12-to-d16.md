<!-- Part 3 of specs/483-process-ident-format/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D12 - the third revision (US7 scenarios 1 to 3, FR-024 and FR-025; T15).** Reopens: escapes above 10% of the last 50 landed
tasks (`make guard-log GUARD=coordinator`'s escapes over main's tick subjects in the same span), or over a quarter of the agent's
last 20 amendments taking more than five rounds (the specs' Review history lines), each figure a GUESS, the plan's. The card: a
`**Who and where:**` list after the rule holding `main_session_alone` and `pool_required`, `git_writes` in Enforced by, the
Escape a list holding `edit_permit` and `escapes_separate`; on the card since `rules.rs` reads rules only from its list lines,
so it grows past about 1.5 KB (1,983 bytes, observed 2026-12-11, method: `wc -c`), the plan's choice, said in pilot.md. why.md: each behavior
paragraph opens with its rule bare, the program writes as `git_writes`' limit. Code (HELD, `make guard-edit`): each exit in
`coordinator_hooks.rs` and its modules names `COORDINATOR_ONLY_ORCHESTRATES.<rule>`; `make process-refs` reruns. pilot.md: each
2026-12-11 note with its change, and each choice as US7 names it.

**D13 - the format review (US7 scenarios 4 and 5, FR-026 and FR-027; T14, after T15).** `docs/process/process-format.md` (the
plan's path): a list line a rule, `` - `<name>` (checked|judged): ``, its text and its scenario, US7 scenario 5's list. Checked,
red-green in a new `process_idents/format.rs`: each checked rule not already held (`rules.rs`, `refs.rs`, `summary.rs`,
`ident.rs` keep theirs), scenario 4's `[A-Z][A-Z0-9_]*_OK` outside backticks and an ident name ending `_OK` among them, a
new-layout ident only. Judged: `.claude/agents/process-format.md`, its tier in `agent_models.rs` (Opus at medium, as
`record-format`; a GUESS), given one ident's directory and the standards file, never its author's context. Owed as
`record-format` is: `make process-format-owed` lists each new-layout ident a delta adds or changes; each pass's findings are rows
of `docs/records/review-ledger/`, one a finding (or "caught nothing"), written by the session as for every reviewer, and its
verdict is kept nowhere under `results/` (a verdict is a conclusion, US5 scenario 11) nor in history.md (a review done, which
US7 scenario 5's judged rule keeps out); pilot.md gives the pilot's (scenario 7). The plan's choice.
The roll-out's wave: a check-wave over every rewritten ident. First run: the pilot after T15.

**D14 - the history quiz (US7 scenario 6, FR-028; T16, after T15).** A writer agent given the source and no history.md writes
`measurements/quiz/questions.md`: ten questions (a GUESS), each with its answer and source, read in the order task lines,
request.md, arbiter rulings, then transcripts only for the pilot or where they are an answer's only record. `make history-quiz
IDENT=` writes the readers' bundles (the directory; it less history.md; on the pilot alone, the full source, the key held back)
and the grader's under `measurements/quiz/<UTC>Z/`, outside `results/` and listed by no history.md entry (US7 scenario 6, its
exception); the session dispatches the readers, then the grader, and the run keeps the grader's
counts and each dispatch's token counts. The pilot's run comes before the GM decides. At the roll-out, five idents (a GUESS,
the session's answer to his cost question of 2026-12-11) are quizzed, chosen by criteria when the roll-out starts: the oldest
or longest history, the most escaped, one reopened, a small simple one and one re-proposed in a transcript. A rerun is made
only when an ident's history.md changes, and reuses its stored questions.

**D15 - the decision quiz (US8 scenarios 1 to 4, FR-030 and FR-031; T30, T28 folded in; amends D14).** Renamed whole, the plan's
choice of reach: `make history-quiz` becomes `make decision-quiz`, the gate's `check history-quiz` and its module
`checks/history_quiz.rs` and `history_quiz/` become `decision-quiz`, `decision_quiz.rs` and `decision_quiz/`, the bundles' `l7r-history-quiz/` becomes `l7r-decision-quiz/`;
no alias is kept (US8 scenario 1: the old name goes). The question-writer's bundle tells it to write about half scenario questions
(a GUESS, the session's): a situation, then what the guard does, which escape applies and what to do instead, keyed to the
rule's exit in the code (a citing file refs.json lists, with the exit's line as found there) and its task line; it is given those code files
and no file of the ident's directory but refs.json, which is generated (the plan's choice). History questions stay as D14 has
them. `READERS="reader [no-history] [full-source]"` names a run's readers: unset, an ident's first run has D14's three; a rerun
names only `reader`, and the grader grades the readers it has; `AGENTS=` records the named roles alone. A run is owed when
any file of the decision (CLAUDE.md, why.md, history.md, ident.json, `measurements/CLAUDE.md`) or a
`measurements/quiz/questions*.md` has changed since the last run (the plan's test: those files' blob ids, kept in `run.json`;
refs.json, generated, a measurement script such as the pilot's `measurements/git-writes.py`, and the run directories are not
the decision's files, the plan's reading of US8 scenario 3; the pilot's directory listed whole, 2026-12-12), replacing
D14's history.md alone. The summary states the bar: PASS at no answer confidently wrong, else the questions that are.
The pilot: scenario questions written into `measurements/quiz/questions-3.md` (the plan's name, as `questions-2.md` stands)
until about half the set (14 history questions stand, observed 2026-12-12, method: the `## Q` headings of `questions.md` and
`questions-2.md`); then, for each confidently wrong answer, the pilot's files edited from the key's named source (never from the
key's wording), `make process-refs` and `check process-idents` run, and a rerun with `READERS=reader`, until a run passes. Each
run stays under `measurements/quiz/<UTC>Z/` as D14 keeps it.

**D16 - the capture rules and the pilot's two gaps (US8 scenario 5, FR-031 and FR-032; T29; amends D13).** Four judged rules
added to `docs/process/process-format.md` in D13's form, each with its scenario; the names are the plan's:
`history_on_change` (every change to a rule's behavior adds a history.md entry; 483 T19 checks a cited exit with the roll-out, the check below a task line), `reasons_sourced`
(each entry's reasons taken from its named source, the feature and task or ruling it names; `--format-bundle` adds to each
ident's bundle the text each entry names - the task's line from that feature's tasks.md or tasks-done.md, the request.md
section or ruling - and the agent judges each reason against it), `rules_testable` (the plan's reading of "every rule has a scenario the quiz can test": each named rule gives, on the card
or in why.md, what happens when it fires, its escape and what to do instead, enough to answer a scenario question) and
`scope_and_reason` (each named rule states what it covers and why, on the card or in why.md). The check is `process_idents`'
(the plan's place): a ticked line of a `specs/*/tasks.md` or `tasks-done.md`, ticked after the check lands, that declares a
change to `<IDENT>.<rule>` of a new-layout ident is refused unless that ident's history.md names its `<feature> T<n>`. The
marker that declares the change is the plan's choice: `changes <IDENT>.<rule>` on the task line; a line citing a rule
without it is not read (scenario 5, FR-013).
`.claude/agents/process-format.md` names the four among the rules it reads. The pilot: Q7's reason (the first amendment agent
only drafted because a subagent cannot dispatch) goes into the history.md entry on that agent as a reason of its Weighed or
Rejected bullet, taken from the source Q7's key names; Q10's (`scratchpad_reads` covers any Claude scratchpad, since a handover
is often an earlier session's) goes on the card's `scratchpad_reads` line and why.md's paragraph on it, likewise; `make
process-refs` reruns and `check process-idents` passes.

