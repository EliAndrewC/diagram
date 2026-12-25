# Feature report - 477-lane-builder-followups

Written by `make feature-report F=477` from 81102 events (2026-12-06T14:24 to 2026-12-25T10:05 UTC), 1155 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 477's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 199 h 21 min | 71% |
| idle (over an hour) | 155 h 57 min | - |
| other tool | 43 h 27 min | 16% |
| waiting: a background run | 11 h 34 min | 4% |
| review | 6 h 04 min | 2% |
| waiting: builder | 4 h 29 min | 2% |
| tests | 4 h 21 min | 2% |
| waiting: the GM | 3 h 27 min | 1% |
| feature step | 3 h 11 min | 1% |
| waiting: subagent | 42 min | 0% |
| waiting: general-purpose | 32 min | 0% |
| dispatching: spec review | 23 min | 0% |
| waiting: round-arbiter | 18 min | 0% |
| waiting: spec-fidelity | 18 min | 0% |
| waiting: spec-cycle | 11 min | 0% |
| waiting: fork | 10 min | 0% |
| waiting: spec-amend | 7 min | 0% |
| waiting: measure-reader | 7 min | 0% |
| edit | 7 min | 0% |
| dispatching: other subagent | 6 min | 0% |
| dispatching: claims check | 5 min | 0% |
| waiting: spec-fidelity-verify | 4 min | 0% |
| waiting: process-format | 2 min | 0% |
| writing the spec | 2 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| waiting: message-check | 1 min | 0% |
| land | 1 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| docs | 0 min | 0% |

The session's own time above; its 31463 subagent tool call(s) (of 39638) are counted apart (0 by the subagent transcripts, 30179 by the hook's `by`, 1284 by the agents' windows - an estimate; plan D30). The subagents' own work: 1011 run(s), 179 h 29 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 9 part(s), 161266 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19889 bytes, rows - to T664)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19935 bytes, rows T680 to T166)
- `report/02-the-critical-path-and-what-was-spent-3.md` (19932 bytes, rows T167 to T423)
- `report/02-the-critical-path-and-what-was-spent-4.md` (19979 bytes, rows T444 to T664)
- `report/02-the-critical-path-and-what-was-spent-5.md` (19934 bytes, rows T680 to T309)
- `report/02-the-critical-path-and-what-was-spent-6.md` (19956 bytes, rows T286 to T627)
- `report/02-the-critical-path-and-what-was-spent-7.md` (19932 bytes, rows T626 to T144)
- `report/02-the-critical-path-and-what-was-spent-8.md` (19956 bytes, rows T145 to T487)
- `report/02-the-critical-path-and-what-was-spent-9.md` (4947 bytes, rows T484 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 13 h 03 min |
| make builder-checks | 9 h 00 min |
| Bash | 5 h 55 min |
| make lint-fix | 4 h 23 min |
| make crate-checks | 3 h 34 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| builder | 442 | BLOCKED 3, CLEAR 47, FAIL 5, PASS 3, findings 387 |
| spec-fidelity | 403 | BLOCKED 50, CLEAR 280, clean 5, findings 22 |
| message-check | 38 | FAIL 22, PASS 34 |
| general-purpose | 31 | findings 16 |
| round-arbiter | 22 | CLEAR 10, findings 11 |
| spec-amend | 21 | FAITHFUL 4, findings 17 |
| measure-reader | 8 | findings 2 |
| escalation-check | 7 | findings 3 |
| spec-cycle | 7 | CHANGES REQUIRED 2, FAITHFUL 6, findings 8 |
| fork | 5 | clean 1, findings 3 |
| process-format | 3 | - |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | pool-idle-hooks | 10 |
| message-check | guard-messages | 4 |
| message-check | set-down-hooks | 4 |
| message-check | wake-calls-hooks | 3 |
| message-check | workflow-hooks | 3 |
| spec-fidelity | plan-477-lane-builder-followups-T344-fb28bb90 | 3 |
| spec-fidelity | plan-477-lane-builder-followups-T476-aee352d0 | 3 |
| spec-fidelity | plan-477-lane-builder-followups-blocks-T648-4dfb2436 | 3 |
| message-check | agent-prefix-hooks | 2 |
| message-check | check-bundle-hooks | 2 |
| message-check | context-cap-hooks | 2 |
| message-check | coordinator-hooks | 2 |
| message-check | no-poll-hooks | 2 |
| round-arbiter | arbiter-round-spec-fidelity-plan-477-lane-builder-followups-t398-3 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T295-a00c02e1 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T296-79867ddb | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T303-aee352d0 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T309-a00c02e1 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T314-fb28bb90 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T343-a00c02e1 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T353-aee352d0 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T356-aee352d0 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T399-aee352d0 | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T548-79867ddb | 2 |
| spec-fidelity | plan-477-lane-builder-followups-T750-46769ccb | 2 |

## Process signals

- gates: already-verified 1, green 23, red 12
- spec rounds: none recorded
- plan reviews BLOCKED: 321 recorded in commits, 50 returned
- reversals (A -> B -> A): 6 - protocol.rs 18:17; research_pointers.rs 17:44; finished_run_hooks.rs 14:08; change_kind.rs 14:00; stop_tests.rs 19:45; spec-fidelity.md 12:56
- check dispatches 0 over 350596 changed lines: cascade ratio 0.00
- tasks ticked: 744 of 745
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 744 (0.000) tagged of 744 tasks ticked; untagged `[bugfix]` lines naming a commit: 27; unclassified: 7 (all three counted: 34 of 744 (0.046, about 1 in 21.9))

## Tripwires (FR-010) - what fired, or would have

- 18:17 reversal:/diagram/.worktrees/b2/rust/guard/shared/src/protocol.rs
- 17:44 reversal:/diagram/.worktrees/b5/rust/gate/crates/checks/src/checks/research_pointers.rs
- 05:50 red-gate
- 14:08 reversal:/diagram/.worktrees/b4/rust/guard/src/guards/finished_run_hooks.rs
- 14:00 reversal:/diagram/.worktrees/b3/rust/guard/shared/src/change_kind.rs
- 19:45 reversal:/diagram/.worktrees/b1/rust/guard/shared/src/lane_wake/stop_tests.rs
- 12:56 reversal:/diagram/.worktrees/b2/.claude/agents/spec-fidelity.md

## What each check cost, per changed line (350596 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 370 | 11 h 41 min | 79735k | 2465.4k | 0.001 | 0.2k |
| spec-fidelity-verify | 13 | 42 min | 5723k | 142.2k | 0.000 | 0.0k |
| message-check | 58 | 9 min | 1008k | 52.5k | 0.000 | 0.0k |
| escalation-check | 7 | 2 min | 410k | 9.8k | 0.000 | 0.0k |
| process-format | 2 | 3 min | 62k | 17.4k | 0.000 | 0.0k |

This report took 175.7 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
