# Feature report - 461-landing-lane

Written by `make feature-report F=461` from 35709 events (2026-11-27T15:35 to 2026-12-01T06:06 UTC), 388 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 461's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes is cut at its table's rows into parts of at most 65536 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 44 h 39 min | 77% |
| idle (over an hour) | 28 h 43 min | - |
| other tool | 3 h 15 min | 6% |
| waiting: a background run | 2 h 55 min | 5% |
| waiting: the GM | 2 h 51 min | 5% |
| spec-kit step | 1 h 31 min | 3% |
| waiting: general-purpose | 1 h 07 min | 2% |
| waiting: spec-fidelity | 26 min | 1% |
| waiting: subagent | 18 min | 1% |
| waiting: spec-fidelity-verify | 12 min | 0% |
| tests | 12 min | 0% |
| review | 9 min | 0% |
| waiting: spec-amend | 3 min | 0% |
| docs | 2 min | 0% |
| writing the spec | 2 min | 0% |
| waiting: escalation-check | 2 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| land | 1 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| dispatching: claims check | 1 min | 0% |
| dispatching: spec review | 1 min | 0% |
| waiting: message-check | 0 min | 0% |
| edit | 0 min | 0% |
| gate | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 15475 subagent tool call(s) (of 16913) are counted apart (0 by the subagent transcripts, 15475 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 702 run(s), 74 h 00 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 67495 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (65505 bytes, rows - to T162)
- `report/02-the-critical-path-and-what-was-spent-2.md` (2325 bytes, rows T161 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 1 h 25 min |
| make builder-brief | 52 min |
| make builder-checks | 25 min |
| make owe | 11 min |
| make repair-moot | 10 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 248 | BLOCKED 7, CLEAR 24, PASS 1, findings 264 |
| spec-fidelity | 141 | BLOCKED 31, CHANGES REQUIRED 3, CLEAR 96, NOT-REVIEWABLE 2, findings 1 |
| message-check | 14 | FAIL 1, PASS 16, findings 1 |
| escalation-check | 13 | findings 13 |
| spec-fidelity-verify | 5 | CHANGES REQUIRED 9, FAITHFUL 7 |
| round-arbiter | 4 | findings 4 |
| fork | 3 | findings 4 |
| Explore | 1 | - |
| claude-code-guide | 1 | - |
| spec-amend | 1 | findings 2 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | guard-messages | 14 |
| spec-fidelity | plan-461-landing-lane-T20-15ca83cd | 4 |
| spec-fidelity | plan-461-landing-lane-T35-31902698 | 4 |
| spec-fidelity | plan-451-time-retro-and-efficiency-T530-33952447 | 3 |
| spec-fidelity | plan-461-landing-lane-T12-33952447 | 3 |
| spec-fidelity | plan-461-landing-lane-T126-15ca83cd | 3 |
| spec-fidelity | plan-461-landing-lane-T15-de6c9d0b | 3 |
| spec-fidelity | plan-461-landing-lane-T101-de6c9d0b | 2 |
| spec-fidelity | plan-461-landing-lane-T120-09292c8e | 2 |
| spec-fidelity | plan-461-landing-lane-T125-33952447 | 2 |
| spec-fidelity | plan-461-landing-lane-T143-33952447 | 2 |
| spec-fidelity | plan-461-landing-lane-T151-33952447 | 2 |
| spec-fidelity | plan-461-landing-lane-T152-15ca83cd | 2 |
| spec-fidelity | plan-461-landing-lane-T153-33952447 | 2 |
| spec-fidelity | plan-461-landing-lane-T24-15ca83cd | 2 |
| spec-fidelity | plan-461-landing-lane-T52-15ca83cd | 2 |

## Process signals

- gates: green 17, red 4
- spec rounds: none recorded
- plan reviews BLOCKED: 97 recorded in commits, 31 returned
- reversals (A -> B -> A): 8 - pass.rs 21:17; pass.rs 21:22; run.rs 21:48; tests.rs 23:47; policy.rs 04:32; run.rs 05:44; policy.rs 07:01; policy.rs 07:02
- check dispatches 0 over 132397 changed lines: cascade ratio 0.00
- tasks ticked: 262 of 262

## Tripwires (FR-010) - what fired, or would have

- 21:17 reversal:/diagram/.clones/diagram-backlog-t269/rust/guard/src/guards/stall_watchdog_hooks/pass.rs
- 21:22 reversal:/diagram/.clones/diagram-backlog-t269/rust/guard/src/guards/stall_watchdog_hooks/pass.rs
- 21:48 reversal:/diagram/.clones/diagram-backlog-t269/rust/gate/crates/lane/src/runner/run.rs
- 23:47 reversal:/diagram/.clones/diagram-backlog-t269/rust/gate/crates/lane/src/runner/run/tests.rs
- 04:32 reversal:/diagram/.clones/diagram-backlog-t269/rust/guard/shared/src/builder_queue/policy.rs
- 05:44 reversal:/diagram/.clones/diagram-backlog-b1/rust/gate/crates/lane/src/runner/run.rs
- 07:01 reversal:/diagram/.clones/diagram-backlog-t271/rust/guard/shared/src/builder_queue/policy.rs
- 07:02 reversal:/diagram/.clones/diagram-backlog-t271/rust/guard/shared/src/builder_queue/policy.rs

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T258 | 11 h 49 min | 0 min | 11 h 49 min | 0 | 709 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T258 | 13:09-00:58 | the tick or the last event | 17 | 34 | 0 | 675 | general-purpose x6 (40 min) |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T258 | 13:09 | started (`make task-start`) | |
| T258 | 13:13 | general-purpose returned findings (7 min) | |
| T258 | 13:14 | general-purpose returned findings (7 min) | |
| T258 | 13:21 | general-purpose returned findings (7 min) | |
| T258 | 13:23 | general-purpose returned findings (10 min) | |
| T258 | 13:32 | general-purpose returned findings (8 min) | |
| T258 | 13:32 | general-purpose returned findings (9 min) | |
| T258 | 13:36 | general-purpose returned findings (4 min) | |
| T258 | 13:40 | general-purpose returned findings (3 min) | |
| T258 | 00:58 | ticked | |

## What each check cost, per changed line (132397 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 135 | 5 h 49 min | 25466k | 1142.4k | 0.001 | 0.2k |
| spec-fidelity-verify | 17 | 38 min | 4539k | 102.6k | 0.000 | 0.0k |
| escalation-check | 13 | 5 min | 607k | 22.0k | 0.000 | 0.0k |
| message-check | 18 | 3 min | 324k | 25.4k | 0.000 | 0.0k |

This report took 62.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
