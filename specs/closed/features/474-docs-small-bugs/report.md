# Feature report - 474-docs-small-bugs

Written by `make feature-report F=474` from 9140 events (2026-12-01T13:38 to 2026-12-03T15:32 UTC), 85 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 474's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 24 h 51 min | - |
| thinking | 15 h 15 min | 61% |
| waiting: a background run | 7 h 40 min | 31% |
| other tool | 1 h 23 min | 6% |
| spec-kit step | 9 min | 1% |
| waiting: general-purpose | 7 min | 0% |
| waiting: spec-amend | 6 min | 0% |
| review | 4 min | 0% |
| waiting: spec-fidelity-verify | 4 min | 0% |
| waiting: spec-fidelity | 4 min | 0% |
| land | 4 min | 0% |
| waiting: the GM | 2 min | 0% |
| waiting: escalation-check | 2 min | 0% |
| docs | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: spec-cycle | 1 min | 0% |
| waiting: tier-cycle | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: message-check | 0 min | 0% |
| edit | 0 min | 0% |
| tests | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 3285 subagent tool call(s) (of 4077) are counted apart (0 by the subagent transcripts, 3285 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 171 run(s), 11 h 47 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 21753 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19960 bytes, rows - to T32)
- `report/02-the-critical-path-and-what-was-spent-2.md` (2128 bytes, rows T35 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-next | 24 min |
| make builder-brief | 16 min |
| make file-staged | 10 min |
| Bash | 9 min |
| make lint-changed | 6 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 73 | FAIL 2, PASS 1, findings 71 |
| spec-fidelity | 26 | CHANGES REQUIRED 2, CLEAR 1, clean 1, findings 11 |
| spec-amend | 20 | CHANGES REQUIRED 1, FAITHFUL 5, findings 13 |
| tier-cycle | 11 | findings 14 |
| escalation-check | 5 | findings 5 |
| quote-check | 4 | findings 3 |
| record-format | 4 | findings 2 |
| spec-cycle | 3 | CHANGES REQUIRED 6, FAITHFUL 10, findings 16 |
| impl-drift | 2 | findings 2 |
| message-check | 2 | FAIL 1, PASS 1 |
| source-reader | 2 | findings 2 |
| modal-depiction | 1 | findings 1 |
| modal-form | 1 | findings 1 |
| round-arbiter | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| impl-drift | claims-hrine-a-village-district-s-shrine-grove-and-burial-side-knob | 2 |
| message-check | guard-messages | 2 |
| quote-check | q-0001 | 2 |
| record-format | q-0001 | 2 |

## Process signals

- gates: red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 1 - on_main.rs 13:12
- check dispatches 14 over 6145 changed lines: cascade ratio 0.00
- tasks ticked: 50 of 51
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 50 (0.000) tagged of 50 tasks ticked; untagged `[bugfix]` lines naming a commit: 2; unclassified: 1 (all three counted: 3 of 50 (0.060, about 1 in 16.7))

## Tripwires (FR-010) - what fired, or would have

- 13:12 reversal:/diagram/.clones/diagram-backlog-b1/rust/guard/shared/src/builder_queue/policy/on_main.rs

## What each check cost, per changed line (6145 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 16 | 1 h 32 min | 26290k | 272.8k | 0.003 | 4.3k |
| spec-fidelity-verify | 9 | 26 min | 3360k | 74.2k | 0.001 | 0.5k |
| escalation-check | 5 | 4 min | 391k | 18.8k | 0.001 | 0.1k |
| quote-check | 3 | 4 min | 328k | 13.3k | 0.000 | 0.1k |
| impl-drift | 2 | 0 min | 257k | 2.3k | 0.000 | 0.0k |
| record-format | 2 | 2 min | 246k | 8.4k | 0.000 | 0.0k |
| source-reader | 2 | 1 min | 232k | 7.4k | 0.000 | 0.0k |
| modal-depiction | 1 | 1 min | 187k | 4.3k | 0.000 | 0.0k |
| message-check | 2 | 1 min | 42k | 7.0k | 0.000 | 0.0k |
| modal-form | 1 | 0 min | 40k | 1.8k | 0.000 | 0.0k |

This report took 51.8 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
