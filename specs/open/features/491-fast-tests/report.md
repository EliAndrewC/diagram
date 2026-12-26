# Feature report - 491-fast-tests

Written by `make feature-report F=491` from 26179 events (2026-12-16T18:52 to 2026-12-26T13:47 UTC), 151 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 491's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## What was carried at the close, and not done here

Closed on the GM's words of 2026-12-26 (`request.md`, "compiling moves out, the test work stops, 491 closes"). None of these is claimed as
met or measured:

| what | requirement | task |
|---|---|---|
| the final reading of the promotion checks' minutes, not before 2026-12-28T10:44Z, with the branch figures of the census follow-ups' modules | FR-002, FR-006, SC-003 | S1932 |
| the 187 branch arms of lane `runner::run` that no unit test reaches | FR-002, SC-001 | S1905 |
| the real-git tests outside the kept five, and the unit tests that still start `git` or `make` | FR-001, FR-003, SC-001 | S1903, S1483 |
| the hook suites, none refactored | FR-005 | S1933 |
| the map crates' tests, once map work is on | the census | S1723 |
| compiling: the promotion's own builds | FR-008, FR-009 | S1934 |
| compiling: the builders' builds, the cache, the waits, the four-hourly look | FR-008 | S1516, S1749, S1811, S1721, S1917, S1927 |

**The tier's figures are interim**: test-side 572 to 222 minutes and build-side 958 to 1,771, each over two days, the second two ending at the
last landing (measured 2026-12-26, `t10-sides.py`). S1932 takes the final reading.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 207 h 09 min | - |
| thinking | 101 h 38 min | 44% |
| other tool | 84 h 43 min | 36% |
| tests | 19 h 20 min | 8% |
| waiting: a background run | 10 h 53 min | 5% |
| waiting: the GM | 7 h 26 min | 3% |
| waiting: subagent | 2 h 49 min | 1% |
| review | 2 h 44 min | 1% |
| feature step | 55 min | 0% |
| docs | 23 min | 0% |
| edit | 22 min | 0% |
| waiting: spec-amend | 16 min | 0% |
| dispatching: spec review | 15 min | 0% |
| waiting: round-arbiter | 6 min | 0% |
| waiting: spec-fidelity-verify | 4 min | 0% |
| waiting: message-check | 3 min | 0% |
| waiting: spec-cycle | 3 min | 0% |
| waiting: general-purpose | 3 min | 0% |
| waiting: measure-reader | 2 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 1441 subagent tool call(s) (of 12440) are counted apart (0 by the subagent transcripts, 1441 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 192 run(s), 8 h 04 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 3 part(s), 41542 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19879 bytes, rows - to all)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19985 bytes, rows - to T59)
- `report/02-the-critical-path-and-what-was-spent-3.md` (2310 bytes, rows T64 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 34 h 43 min |
| make builder-checks | 28 h 16 min |
| make builder-done | 5 h 26 min |
| make wait-reply | 2 h 23 min |
| make crate-checks | 2 h 02 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 143 | BLOCKED 17, CHANGES REQUIRED 1, CLEAR 110, findings 1 |
| round-arbiter | 13 | BLOCKED 1, CLEAR 4, findings 4 |
| spec-amend | 8 | CHANGES REQUIRED 1, FAITHFUL 7, findings 11 |
| spec-cycle | 8 | BLOCKED 1, FAITHFUL 4, NOT-REVIEWABLE 1, findings 2 |
| measure-reader | 7 | findings 4 |
| message-check | 4 | FAIL 2, PASS 2 |
| general-purpose | 3 | findings 1 |
| escalation-check | 2 | FAITHFUL 1, findings 2 |
| builder | 1 | - |
| spec-fidelity-verify | 1 | CHANGES REQUIRED 2, FAITHFUL 3, NOT-REVIEWABLE 1, findings 2 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| round-arbiter | arbiter-round-spec-fidelity-plan-485-task-procedures-by-kind-t176-3 | 3 |
| message-check | builder-brief-hooks | 2 |
| message-check | pool-idle-hooks | 2 |
| spec-fidelity | plan-491-fast-tests-T31-fb28bb90 | 2 |
| spec-fidelity | plan-491-fast-tests-T33-aee352d0 | 2 |
| spec-fidelity | plan-491-fast-tests-T39-a73ab23d | 2 |
| spec-fidelity | plan-491-fast-tests-T40-aa471ecd | 2 |
| spec-fidelity | plan-491-fast-tests-T55-a4adae92 | 2 |
| spec-fidelity | plan-491-fast-tests-T62-79867ddb | 2 |
| spec-fidelity | plan-491-fast-tests-T68-a73ab23d | 2 |
| spec-fidelity | plan-491-fast-tests-T75-e5c77860 | 2 |
| spec-fidelity | plan-491-fast-tests-T85-a73ab23d | 2 |
| spec-fidelity | plan-491-fast-tests-T86-aee352d0 | 2 |
| spec-fidelity | plan-491-fast-tests-blocks-T19-33be0add | 2 |

## Process signals

- gates: green 1, red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 18 recorded in commits, 17 returned
- reversals (A -> B -> A): 2 - facts.rs 11:30; arena.rs 21:42
- check dispatches 0 over 135923 changed lines: cascade ratio 0.00
- tasks ticked: 91 of 92
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 91 (0.000) tagged of 91 tasks ticked; untagged `[bugfix]` lines naming a commit: 1; unclassified: 0 (all three counted: 1 of 91 (0.011, about 1 in 91.0))

## Tripwires (FR-010) - what fired, or would have

- 11:30 reversal:/diagram/.worktrees/b4/rust/guard/shared/src/builder_queue/facts.rs
- 21:42 reversal:/diagram/.worktrees/b4/rust/gate/crates/lane/src/runner/arena.rs

## What each check cost, per changed line (135923 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 130 | 3 h 18 min | 17936k | 787.3k | 0.001 | 0.1k |
| spec-fidelity-verify | 9 | 21 min | 2149k | 73.3k | 0.000 | 0.0k |
| escalation-check | 3 | 2 min | 180k | 7.4k | 0.000 | 0.0k |
| message-check | 5 | 1 min | 79k | 3.7k | 0.000 | 0.0k |

This report took 233.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
