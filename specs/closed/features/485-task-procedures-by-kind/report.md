# Feature report - 485-task-procedures-by-kind

Written by `make feature-report F=485` from 13743 events (2026-12-12T18:54 to 2026-12-25T08:12 UTC), 292 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 485's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 48 h 19 min | 60% |
| idle (over an hour) | 47 h 46 min | - |
| other tool | 12 h 26 min | 15% |
| waiting: a background run | 11 h 41 min | 15% |
| tests | 2 h 26 min | 3% |
| waiting: the GM | 2 h 09 min | 3% |
| review | 1 h 17 min | 2% |
| waiting: subagent | 36 min | 1% |
| feature step | 31 min | 1% |
| waiting: spec-fidelity | 14 min | 0% |
| dispatching: other subagent | 12 min | 0% |
| waiting: builder | 11 min | 0% |
| waiting: round-arbiter | 6 min | 0% |
| dispatching: spec review | 6 min | 0% |
| waiting: process-format | 6 min | 0% |
| edit | 3 min | 0% |
| waiting: escalation-check | 2 min | 0% |
| waiting: spec-amend | 1 min | 0% |
| waiting: decision-quiz-reader | 1 min | 0% |
| docs | 1 min | 0% |
| waiting: measure-reader | 1 min | 0% |
| writing the spec | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 3093 subagent tool call(s) (of 6409) are counted apart (0 by the subagent transcripts, 3080 by the hook's `by`, 13 by the agents' windows - an estimate; plan D30). The subagents' own work: 247 run(s), 18 h 38 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 3 part(s), 40831 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19985 bytes, rows - to T124)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19998 bytes, rows T94 to T58)
- `report/02-the-critical-path-and-what-was-spent-3.md` (1480 bytes, rows T62 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 3 h 53 min |
| make builder-done | 3 h 19 min |
| Bash | 1 h 29 min |
| make file-staged | 44 min |
| make lint-fix | 25 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 163 | BLOCKED 14, CHANGES REQUIRED 1, CLEAR 128, FAITHFUL 1, findings 1 |
| builder | 38 | BLOCKED 1, CLEAR 8, findings 28 |
| round-arbiter | 17 | BLOCKED 1, CLEAR 2, findings 13 |
| escalation-check | 6 | findings 6 |
| spec-cycle | 4 | FAITHFUL 5, findings 3 |
| decision-quiz-reader | 3 | findings 3 |
| process-format | 3 | - |
| spec-amend | 3 | FAITHFUL 4, findings 10 |
| decision-quiz-grader | 2 | findings 2 |
| decision-quiz-writer | 1 | findings 1 |
| measure-reader | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-485-task-procedures-by-kind-blocks-T176-c6d83d6c | 3 |
| round-arbiter | arbiter-round-spec-fidelity-plan-477-lane-builder-followups-t462-3 | 2 |
| spec-fidelity | plan-485-task-procedures-by-kind-T04-aee352d0 | 2 |

## Process signals

- gates: already-verified 1, green 4, red 2
- spec rounds: none recorded
- plan reviews BLOCKED: 114 recorded in commits, 14 returned
- reversals (A -> B -> A): 1 - task_add.rs 12:15
- check dispatches 0 over 30291 changed lines: cascade ratio 0.00
- tasks ticked: 175 of 176
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 175 (0.000) tagged of 175 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 175 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 12:15 reversal:/diagram/.worktrees/b1/rust/gate/crates/task/src/task_add.rs

## What each check cost, per changed line (30291 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 145 | 3 h 33 min | 16906k | 812.5k | 0.005 | 0.6k |
| spec-fidelity-verify | 6 | 10 min | 3339k | 35.8k | 0.000 | 0.1k |
| escalation-check | 6 | 2 min | 373k | 12.3k | 0.000 | 0.0k |
| process-format | 3 | 10 min | 244k | 50.6k | 0.000 | 0.0k |

This report took 107.2 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
