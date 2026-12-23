# The GM's rulings sorted: parts 1 and 2 of `docs/gm-rulings/`

Every entry of `docs/gm-rulings/part-1.md` (14) and `part-2.md` (21, two of them sub-headings), 2026-12-22 (503 T26, FR-018): 35 entries,
45 lines. An entry on more than one subject has a line for each. T42 has moved them (the last column), T64 does the research pages,
and the source stays until T73.

- **No.**: the part and the entry's place in it. A letter marks one subject of several.
- **Kind**: `work` (how we work), `maps` (how maps are drawn), `setting` (a fact about the setting).
- **Words go to**: `held` where a request or one of T25's dated files has them whole already, by a script that set each quotation against
  every `request.md`, `request/` part and dated rulings file, case, spacing and punctuation aside. Any other file named is still to be
  written or added to, in `specs/503-top-level-tidy/`.
- **State**: `converted` (the decision's directory has a `CLAUDE.md` and no `decision.md`), `waits` (it has not been converted, so the entry
  stays where it is until it is), `new` (no decision covers it; the name is a proposal), `document` (a page or document applies it).
- **Done by T42**: `same` is the script's comparison of the entry in its new place with the entry in `docs/gm-rulings/`, or, for words
  in place already, each of its quotations found in the file named (0 missing). `applied`: the decision or document states the rule and
  names the dated file or request. `held`: the entry stays in `docs/gm-rulings/`, and T73 may not delete it before its decision is
  converted.

## Part 1

| No. | Entry | Which words | Kind | Words go to | What applies it | State | Done by T42 |
|---|---|---|---|---|---|---|---|
| 1.1 | To scale means true size (2026-07-21) | all | maps | `rulings-2026-07-21.md` (T28 writes it) | `MAPS_DRAWN_TRUE_SIZE` | new, made by T28 | T28 moved it |
| 1.2a | Following the research needs no permission (2026-09-12) | "I'm not sure why you would even have to ask me ..." | maps | `rulings-2026-09-12.md` | `MAPS_FOLLOW_RESEARCH_UNASKED` | new | moved: same; applied |
| 1.2b | the same | "if you find more bugs along the way ..." | work | the same file | `DEFECTS_FIXED_WHERE_FOUND`, shared with 1.3c | new | moved: same; applied |
| 1.3a | Away means finish alone (2026-10-04) | not to stop or ask until the work is on main | work | `rulings-2026-10-04.md` | `FEATURE_RUN_UNATTENDED` | new | moved: same; applied |
| 1.3b | the same | the extra review rounds are pre-approved | work | the same file | `ROUND_ARBITER_RULES_AT_TRIPWIRE`: the arbiter now rules on a round past the cap | converted | moved: same; applied |
| 1.3c | the same | each bug or deficiency is something to fix | work | the same file | `DEFECTS_FIXED_WHERE_FOUND`, shared with 1.2b | new | moved: same; applied |
| 1.4 | Make the tests cheap, never hide their cost (2026-09-07) | all | work | `rulings-2026-09-07.md` | `IDLE_SESSION_RUNS_TESTS`, whose text does not say the idle runs are off | waits | held, no words moved: no task converts its decision yet |
| 1.5a | Everything works, not bitwise identical (2026-11-18) | all but the last quotation | work | held: `specs/449-rust-codebase/request.md`, "2026-11-18, exactness again"; the quotations of 2026-11-17 and 2026-10-18 under "2026-11-17, the maps need not be byte-identical" | `DEFECT_IS_WRONG_OUTCOME`, shared with 1.6 | new | in place before T42: same; applied |
| 1.5b | the same | "gotcha; yeah we want to use this port to fix broken things ..." | work | held: the same request, "2026-11-18, exactness again" | `DEFECTS_FIXED_WHERE_FOUND`: each step's known bugs are fixed before the next begins | new | in place before T42: same; applied |
| 1.6 | A defect is a wrong outcome, not a difference (2026-11-19) | all | work | held: the same request, "2026-11-19, the tolerance rule, and not fixing what is not wrong" | `DEFECT_IS_WRONG_OUTCOME`, shared with 1.5a | new | in place before T42: same; applied |
| 1.7 | Stop before homesteads, and talk first (2026-11-21) | all | work | held: the same request, "2026-11-21, stop before the parked hamlet stages (T244)" | `rust/parked/CLAUDE.md`; the code that holds it is `rust/guard/shared/tree_walk/src/parked.rs`, which quotes him | document | in place before T42: same; applied |
| 1.8 | A provincial city's 3,000 include the samurai country estates around it (2026-11-24) | all | setting | `rulings-2026-11-24.md` | research pages 0001, 0173 and 0174 (T64); `rust/mode_a/src/place.rs` draws by it | document | moved: same; the page is left for T64 |
| 1.9a | NOT a ruling: dry plots as rectangles against the canal (2026-11-24) | he never ruled it; what the research shows decides | maps | held: `specs/449-rust-codebase/request.md`, "2026-11-24, the GM never ruled that dry plots are rectangles" | research page 0006 (its drawing page states the rule as the record's own) | document | in place before T42: same; the page is left for T64 |
| 1.9b | the same | what a session said is not to be called his | work | held: `specs/451-time-retro-and-efficiency/request.md`, "2026-11-24: a ruling attributed to the GM names his recorded words (451 T233)" | `GM_ATTRIBUTION_NAMES_HIS_WORDS`, enforced already by `rust/gate/crates/checks/src/checks/gm_attributions.rs` | new | in place before T42: same; applied |
| 1.10a | Four statements about the setting are the GM's canon (2026-11-24) | statement 1, the arches of a shrine's approach | setting | `rulings-2026-11-24.md` | research page 0220 (T64) | document | moved: same; the page is left for T64 |
| 1.10b | the same | statement 2, the walled merchant's compound | setting | the same file | research page 0155 (T64) | document | moved: same; the page is left for T64 |
| 1.10c | the same | statement 3, a setting attentive to its peasantry | setting | the same file | research page 0185 (T64) | document | moved: same; the page is left for T64 |
| 1.10d | the same | statement 4, Hirameki walled in haste | setting | the same file | research page 0002 (T64) | document | moved: same; the page is left for T64 |
| 1.11 | Ryusei's provincial lineages are recent (2026-11-26) | all | setting | `rulings-2026-11-26/part-2.md` | research page 0138 (T64) | document | moved: same; the page is left for T64 |
| 1.12 | Burakumin neighborhoods stand inside a city's walls, at the edge (2026-11-26) | all | setting | `rulings-2026-11-26/part-2.md` | research page 0156, and 0193, which cites it (T64) | document | moved: same; the page is left for T64 |
| 1.13 | The aqueduct's banks drawn 2 px wider for legibility are fine (2026-11-26) | all | maps | `rulings-2026-11-26/part-2.md` | `MAPS_DRAWN_TRUE_SIZE`, as an exception; research page 0141 points at the words (T64) | new, made by T28 | moved: same; joined; the page's pointer is left for T64 |
| 1.14 | 2.8% of a capital's row-house households live outside its wall (2026-11-26) | all | setting | `rulings-2026-11-26/part-2.md` | research page 0181 (T64) | document | moved: same; the page is left for T64 |

## Part 2

| No. | Entry | Which words | Kind | Words go to | What applies it | State | Done by T42 |
|---|---|---|---|---|---|---|---|
| 2.1 | An expedite, for the rest of the session of 2026-11-28, does not wait on the full gate (2026-11-28) | all | work | held: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): an expedite does not go through an hour of checks" | `EXPEDITE_BYPASSES_FULL_GATE`, shared with 2.2 and 2.3; its bound was that session | new | in place before T42: same; applied |
| 2.2 | The true bypass, approved (2026-11-28, evening) | all | work | held: the same request, "The GM, 2026-11-28 (evening): the true expedite bypass, approved" | the same decision; the escape is `EXPEDITE_OK` in `rust/gate/crates/ci/src/ci/gated.rs` | new | in place before T42: same; applied |
| 2.3 | The process fixes themselves bypass the normal procedure (2026-11-28, late evening) | all | work | `rulings-2026-11-28/part-2.md` | the same decision; its bound was that session | new | moved: same; applied |
| 2.4 | A task's box ticks when it reaches develop (2026-12-08) | all | work | held: `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md` | `TASK_TICK_BRANCH`, whose `history.md` names that request and this folder | converted | in place before T42: same; applied |
| 2.5 | A modal's length is not held to 250 words (2026-10-09) | all | maps | `rulings-2026-10-09.md` | `docs/guidance/maps/modals.md`, M3; three agent files repeat it (`modal-form`, `modal-research`, `modal-depiction`) | document | moved: same; applied |
| 2.6 | M21. The older maps are never mentioned (2026-10-04) | all | maps | `rulings-2026-10-04.md` | `docs/guidance/maps/modals/older-maps.md`, M21 | document | moved: same; applied |
| 2.7 | Process decisions are stored where the next session finds their reasoning (2026-11-25) | all | work | `rulings-2026-11-25.md` | `docs/process/process-idents.md` | document | moved: same; applied |
| 2.8 | A terse output style for the main session (2026-11-26) | all | work | `rulings-2026-11-26/part-2.md` | `docs/process/audits/declined-terse-output-style.md` | document | moved: same; applied |
| 2.9 | Three build levers for disk and time (2026-11-26) | all | work | `rulings-2026-11-26/part-2.md` | `docs/process/audits/declined-build-levers.md` | document | moved: same; applied |
| 2.10 | Building the fix beside its reproduction (2026-11-26) | all | work | `rulings-2026-11-26/part-2.md` | `docs/process/audits/declined-split-reproduction.md` | document | moved: same; applied |
| 2.11a | The builders' report has a fixed format (2026-11-25) | all, for the report | work | `rulings-2026-11-25.md` | `BUILDER_REPORT_FIXED_FORMAT`; the format is `scripts/container/builder-report-format.md` | new | moved: same; applied |
| 2.11b | the same | the same words, for building before the plan review returns, which they pre-approved too | work | the same file | `PLAN_REVIEWED_BEFORE_TICK`, with 2.17 | converted | moved: same; applied |
| 2.12 | The host's io is reported, not deciding; its owed steps given back (2026-12-05) | all | work | `rulings-2026-12-05/part-2.md` | `MEASURED_MAX_BUILDERS`, whose step-downs it bears on | waits | held, no words moved: no task converts its decision yet |
| 2.13a | A tier review's edge finding is carried as a task, not fixed in place (2026-12-05) | "is it that our 'fix in place' policy is too rigid ..." | work | held: `rulings-2026-12-05/part-1.md`, RN-073 | `EDGE_FINDING_CARRIED_AS_TASK`; the code is `rust/gate/crates/lane_dispatch/src/review.rs` | new | in place before T42: same; applied |
| 2.13b | the same | "Your other ideas are all good though ..." | work | held: the same file, RN-074 | the same decision | new | in place before T42: same; applied |
| 2.14 | The hooks and guards run develop's copy, main's the fallback (2026-12-07) | all | work | held: `rulings-2026-12-07.md`, RN-101 | `HOOK_AND_GUARD_BRANCH`, the name `docs/process/process-decisions/part-10.md` proposed; the code is `scripts/hooks/l7r-guard.sh` | new | in place before T42: same; applied |
| 2.15 | The parallel builders the measurements support are pre-approved (2026-11-26) | all | work | `rulings-2026-11-26/part-2.md` | `MEASURED_MAX_BUILDERS` | waits | held, no words moved: no task converts its decision yet |
| 2.16 | Clones for sessions, pooled worktrees for builders (2026-11-26) | all | work | `rulings-2026-11-26/part-2.md` | `BUILDER_TREES_FROM_POOL`, in its `history.md`; the clones were given up on 2026-12-02 (463 T140) | converted | moved: same; applied |
| 2.17 | Building begins before a new feature's plan review returns (2026-11-25) | all | work | `rulings-2026-11-25.md` | `PLAN_REVIEWED_BEFORE_TICK`: the review holds the tick, not the start | converted | moved: same; applied |
| 2.18 | What counts as a regression in the regression rate (2026-12-02) | all | work | held: `rulings-2026-12-02.md`, RN-067 | `NEW_TASKS_COUNTED_BY_KIND`, shared with 2.19 | new | in place before T42: same; applied |
| 2.19 | Kinds of new task, counted apart (2026-12-05) | all | work | held: `rulings-2026-12-05/part-1.md`, RN-075 | the same decision | new | in place before T42: same; applied |
| 2.20 | An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h (2026-12-03) | all | work | `rulings-2026-12-03.md` | `COORDINATOR_KEPT_AWAKE`, whose `why.md` says a due owed item is named once | converted | moved: same; applied |
| 2.21 | Round two runs unattended under fixed stop rules (2026-12-03) | all | work | `rulings-2026-12-03.md` | nothing live: the run ended that day; its record is `docs/process/process-decisions/part-8.md` | document | moved: same; the record's pointer moved |

## The new decisions, and who shares each

| Proposed name | Lines here | Entries of parts 3 and 12 it may share (T27 sorts those) |
|---|---|---|
| `MAPS_DRAWN_TRUE_SIZE` (T28) | 1.1, 1.13 | none seen |
| `MAPS_FOLLOW_RESEARCH_UNASKED` | 1.2a | none seen |
| `DEFECTS_FIXED_WHERE_FOUND` | 1.2b, 1.3c, 1.5b | part 3, "FIX DEFECTS WHERE YOU FIND THEM - bugs before new code (2026-08-17)" and "Pre-existing failures are NOT regressions (2026-10-01)" |
| `FEATURE_RUN_UNATTENDED` | 1.3a | part 12, "THE GM STARTS WORK AND LEAVES (2026-08-23)" |
| `DEFECT_IS_WRONG_OUTCOME` | 1.5a, 1.6 | none seen |
| `GM_ATTRIBUTION_NAMES_HIS_WORDS` | 1.9b | none seen |
| `EXPEDITE_BYPASSES_FULL_GATE` | 2.1, 2.2, 2.3 | part 3, "A landing that blocks everything takes the direct route (2026-11-29)" |
| `BUILDER_REPORT_FIXED_FORMAT` | 2.11a | part 3, "The builders' report has a fixed format (2026-11-26)" |
| `EDGE_FINDING_CARRIED_AS_TASK` | 2.13a, 2.13b | none seen |
| `HOOK_AND_GUARD_BRANCH` | 2.14 | none seen |
| `NEW_TASKS_COUNTED_BY_KIND` | 2.18, 2.19 | none seen |

## For T42

- **Words that need what they answered.** "Yes all 4 of those are my canon" (1.10), "for the reasons explained" (1.14) and "the items in the
  table above" (2.11) mean nothing alone. The four statements, the reasons given him and the item approved go beside the words.
- **An ellipsis in a copy.** Where a line says `held`, the place named has the words the entry left out. For 2.10 the longer passage (its
  text opens "You mention that we need to reproduce the issue") stands in `rulings-2026-11-26.md`, "`long-task-minutes`, 15", where 503 T47
  copied it: put the entry's own words beside that. No longer copy was found of 1.2, 1.3 or 2.17, nor of
  the sentence behind the `[look]` of 2.7, by a search of the tracked files for a phrase of each; they are copied as they stand.
- **Held until a conversion**: `IDLE_SESSION_RUNS_TESTS` (1.4) and `MEASURED_MAX_BUILDERS` (2.12, 2.15). Read on
  2026-12-22, feature 500's task files hold no task that converts either.
- **Dated files that exist already** on T25's branch, to add to and not to write over: 2026-11-26, 2026-11-28, 2026-12-03 and 2026-12-05.
- **A day split into parts** is refused by the attribution check until T91 lands (2.3, 2.12).
