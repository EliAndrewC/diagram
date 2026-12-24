# 524-lane-builder-followups-15 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-24 -->
### T05 (the gated route's pages still taught the deleted CodeBuild path: found by 523 T14's process-drift)

- **Approach**: the remote build was deleted (449 FR-001a) and the pages teaching the route were not all changed with it. The GATED
  bullet of `docs/process/worktrees/part-2.md`, TWO ROUTES TO MAIN in `docs/process/worktrees/part-3.md` and the dispatcher's row of
  `docs/process/efficiency-tooling/part-2.md` are rewritten to `PAID_CI_RUN_CONDITIONS`'s rules, checked against `picture()` in
  `rust/gate/crates/ci/src/ci/gated.rs` and the push in `scripts/sync-with-main.sh`. Every other site was searched for
  (`git grep -i codebuild` and `ci-off|SKIP-VERIFIED|breaker|remote off` over docs, scripts, `.claude`, the Makefile and `rust/`,
  2026-12-24): `docs/process/reviews/part-1.md` offered a CodeBuild run as a long gate to review beside, and now names `make done`.
  No code and no rule changes.

### T05 Approach (checklist part A)

1. **The goal, in the world.** A session reading how engine code reaches `main` learns the route that runs: checked here, landed by the locked push.
2. **The constraints.** `PAID_CI_RUN_CONDITIONS`'s eight rules and its one escape; 449 FR-001a; the 20,000-byte page bar.
3. **Where each comes from.** The decision's `CLAUDE.md` and `why.md`; the GM's 2026-08-25 ruling that a green local `make done` is the verification, kept in part-3.
4. **Do they describe the world here?** Yes: each condition was read in `gated.rs` and the push in `sync-with-main.sh`.
5. **The order.** After 523 T14's conversion, which is landed; nothing waits for this.
6. **The exits.** Green: no page teaches a build of the gated route, and `make builder-checks` passes. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The two searches above find no page that teaches the deleted route as today's.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks process-drift's finding: a session at `hand-in-base` `origin` waits for a remote build that never runs, or runs `make ci-off`, which is no target.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none: no figure is asked
2. **The population and the share sampled.** every page the line names, read at the lines that teach the gated route, and every other file the searches name
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** `Nothing left.`

<!-- plan-archive: archived 2026-12-24 -->
### T19 (523 T10 found modal-triage.md stating a filter 451 T209 and T212 replaced)

- **Approach**: `.claude/agents/modal-triage.md`, "What this check is for", is brought to what the tool does: a pop-up goes on where
  it repeats words a removed or rewritten sentence changed, where a sentence new on the page repeats three words in a row naming its
  own subject (`addition`, `SUBJECT_WORDS` 3), where a note key its Sources names left the page, or where its `modal-form` is owed
  for a new labeled item (the `held` pages of `rust/gate/crates/owed/src/record/triage.rs`, 451 T226), which the old sentence's
  "only" also left out. Text alone; the agent's rules (A)-(D) and its reply form do not move.
- **Cause and class**: 451 T209 and T212 changed the tool's filter and not the agent's account of it. One search (`git grep` for the
  old rule's words over docs, scripts, .claude, rust and the Makefile, 2026-12-24) found no second site stating it as current: the
  decision's `why.md` holds the addition rule, and its `history.md` names the old rule as replaced.

### T19 Approach (checklist part A)

1. **The goal, in the world.** The triage agent reads, in its contract, the filter the tool applies, so it knows why each pop-up reached it.
2. **The constraints.** `MODAL_ENTRY_DRIFT_CHECKED.tool_clears_first` and `new_label_owes_form`; the agent's rules (A)-(D) unmoved.
3. **Where each comes from.** O: `fires`, `echo` and `addition` in `rust/gate/crates/owed/src/record/triage/change.rs`, `Unit.held` in `triage.rs`, read 2026-12-24; the decision's `why.md` and `history.md`.
4. **Do they describe the world here?** Yes: the code and `why.md` agree, and the agent file alone differed.
5. **The order.** After 451 T209, T212 and T226, all landed; before nothing.
6. **The exits.** Green: `make builder-checks` clean and the sentence naming the code's four reasons. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The search for the old rule's words finds it nowhere stated as current.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks 523 T10's finding: a contract telling its agent a rule the tool dropped.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T36 (three documents state the deleted Python checks as run now)

- **Approach**: the three passages the line names, and the others with the same fault in those documents and their sibling parts, say what the Rust gate
  runs, or are marked history. Read against `make static`'s steps (`scripts/gates/static-run.sh`), `make quick`'s recipe and
  `docs/settings/coverage-exempt.json` (no entries), 2026-12-24.
- **The cause**: 449 T78 (`ad8097a50b`), T158 and T213 deleted the tools and left the prose that taught them.
- **Every site**: `git grep` for pyrefly, ruff, testmon, pytest and mypy over `docs/process/iteration-loop/`,
  `docs/process/efficiency-tooling/`, `docs/process/feature-work/` and `docs/guidance/engine/`, and for pyrefly over the tracked files
  outside `specs/` and `docs/records/`. Beside the three: part-3's coverage exemption, coverage floor and `make quick` bullets,
  part-4's `make quick` and `make done` ladder, part-1's cost table and iteration-loop part-1's testmon paragraph.
- **Left as they stand**: `docs/guidance/engine/rust-tooling.md`, whose pyrefly row says it was dropped and whose scan does look for the
  word; `docs/process/PYTHON_TYPECHECK_ONE_SHOT/`, a retired decision; dated measurements.

### T36 Approach (checklist part A)

1. **The goal, in the world.** A session reading these documents learns the checks the gate runs today.
2. **The constraints.** The task line: say what holds for Rust, or mark the passage history; the GM's quoted words stay as they are.
3. **Where each comes from.** O: `scripts/gates/static-run.sh`, the Makefile's `quick`, `done` and `static`, and
   `docs/process/COVERAGE_FLOOR_FULL/CLAUDE.md`.
4. **Do they describe the world here?** Yes: each statement written was read against those files.
5. **The order.** After 449 T78, T158 and T213, which deleted the tools; before nothing.
6. **The exits.** Green: `make builder-checks` clean and no passage in these documents teaching a deleted check as run now. Red: what
   failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The search under "Every site" returns only history and dated records.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The documents taught commands that no longer exist, `ruff check` and `pyrefly check` among them.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T36 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none taken: three stale passages, found by a search for pyrefly
2. **The population and the share sampled.** the tracked files under docs/ outside docs/records/
3. **What it must run before.** any later edit of the pages the task line names
4. **What is left and where filed.** Nothing left.

<!-- plan-archive: archived 2026-12-24 -->
### T63 (three behaviors of the record checks' answer store have no rule and no owner: the conversion of RECORD_CHECKS_OWED_BY_WORDS left two of them listed as "a behavior no rule of this card states")

- **Approach**: each concern is placed by `docs/process/placement-checklist.md` and becomes one named rule of the decision that owns it, on its card, in `why.md` and in a `history.md` entry with what was weighed, and is cited where the code carries it. No behavior changes: documents and comments alone.
  - **The cause**: the behaviors came with 375 T10, 451 T219, T229, T232 and T249 and 511 T04 and T93, none of which named a rule; the conversion kept to the old row's own rules.
  - **(1) Notes outside the change** go to `DEFECT_IS_WRONG_OUTCOME.outside_note_filed`: the same rule, that only a wrong outcome is work. `DEFECTS_FIXED_WHERE_FOUND` states the filing alone, a part of the concern.
  - **(2) A re-run's wording EDITs** go to `RECORD_CHECKS_OWED_BY_WORDS.rerun_wording_held`: the same rule as its `answer_stands`, that an answer holds while the words it read stand.
  - **(3) The heavy commands' turns** go to `MEMORY_BOUGHT_WITH_TIME.record_takes_turns`: the same rule, time given up for memory. Its summary, which named renders and tests alone, is widened to the record's heavy commands. A landing's bounded wait (900 s, a GUESS) is part of this rule, not of `WAIT_BOUNDED_BY_PRODUCER`, which bounds a session's shell loops. The counts and times stay GUESSes and the rule says so; the audit `docs/process/audits/record-places.md` stays as the mechanism's own.
  - **The sites**: `rust/gate/crates/owed/src/record/owed/answers.rs` and `answers/cli.rs`, `rust/gate/crates/record/src/record/apply_edits/rerun.rs` and `places.rs`, `scripts/gates/entry-gate.sh`, `research/editing-the-record.md`; the tests of each behavior say `Asserts <IDENT>.<rule>`, and each `untested_by_design` entry that said no rule states it is removed or points to the owner. The preflight's wait (`rust/gate/crates/measure/src/preflight.rs`) is named in `why.md` and not cited in its file, whose tests are about the preflight.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| none: no engine code | n/a | n/a | none | n/a |

### T63 Approach (checklist part A)

1. **The goal, in the world.** A session that meets a held EDIT, a note not filed or a command waiting its turn finds one rule that says why, and one decision to weigh before changing it.
2. **The constraints.** `docs/process/placement-checklist.md`; `docs/process/process-format.md`; no behavior changed.
3. **Where each comes from.** O: the code and the history of the tasks named above. The figures in the histories are those tasks' own.
4. **Do they describe the world here?** Read in the code on 2026-12-24: each rule's text against the function it is cited at.
5. **The order.** After 523 T90, which converted the decision. 524 T26 edits the placement checklist, which this task only reads.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks` passes with the three rules on their cards, each cited in code and asserted by a test.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. The finding is the task line's: the behaviors have no owner, so a change to one would be asked of no decision's history (the hand-in asks by citation).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T49 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T49 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-24 -->
### T26 (two rules with no owning process decision, found by 523 T78 converting PLAN_READ_BY_SECTION)

- **Approach**: one new process decision, `MARKDOWN_SIZE_CAPPED`, owns both the 20,000-byte bar and the roll-over of a feature's open files. Its card has six rules: `bar_refused`, `baseline_shrinks`, `appender_rolls`, `units_moved_whole`, `one_writer_rolls`, `merge_passes_once`. Documents and comments alone; no behavior changes.
- **Placement** (docs/process/placement-checklist.md): `FILE_LINE_CAP` leaves documents out and its figure is weighed apart; `RESEARCH_QUESTION_SIZE_CAPPED` counts a page's prose; `PLAN_READ_BY_SECTION` cuts finished records and takes the bar as given; `LARGE_FILE_EDITED_BY_TOOL` and `LOG_ENTRY_IN_ITS_OWN_FILE` say nothing of a size. None fits either rule. One ident and not two, because the roll-over exists to keep a file within the bar, so changing the bar weighs both again. Recorded in the ident's history.md.
- **Sites cited**: `md_size.rs`, `archive.rs` MD_BOUND, `archive/{series,plan_parts,tasks_parts,request,backfill_parts}.rs`, the writers onto staging (`hand_in/plan.rs`, `file_staged/{settled,md_size}.rs`), the Makefile's `_doc-checks`, and the four other constants that hold the same bar (`tree/src/checks.rs`, `split_doc.rs`, `handoff.rs`, `downloads/parts.rs`), which read `PROCESS: GUESS` though the figure is the GM's (484 spec US4 scenario 1). The tests that assert a rule name it.
- **Mended in passing**: `plan_parts.rs`'s comment said `make task-add` rolls the plan over, which 477 T588 ended; a row of the citation baseline named a file moved since; `PLAN_READ_BY_SECTION/why.md` said the bar had no owner.

### T26 Approach (checklist part A)

1. **The goal, in the world.** A reader of the size bar or of a roll-over finds the decision behind it, its reasons and what would reopen it.
2. **The constraints.** docs/process/process-format.md; the placement checklist; a light tree, so no code.
3. **Where each comes from.** G: the bar's figure, 484 request.md, "The size bar". The rest: the task lines and commits history.md names.
4. **Do they describe the world here?** Each rule was read from the code as it stands.
5. **The order.** Before 524 T27, whose fault is in the finished records' merge.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `check process-idents` passes with the ident, its citations and its tests' rules.
10. **Before moving a constant.** n/a, none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: a rule without its owner recorded, no defect of the map.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

