# Feature report - 525-faster-promotions

Written by `make feature-report F=525` from 41270 events (2026-12-24T16:47 to 2026-12-28T00:50 UTC), 13 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 525's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 70 h 50 min | 42% |
| thinking | 34 h 11 min | 20% |
| waiting: a background run | 23 h 35 min | 14% |
| idle (over an hour) | 21 h 30 min | - |
| tests | 15 h 33 min | 9% |
| waiting: round-arbiter | 5 h 14 min | 3% |
| review | 4 h 15 min | 3% |
| waiting: source-applicability | 3 h 43 min | 2% |
| waiting: source-reader | 2 h 47 min | 2% |
| docs | 2 h 11 min | 1% |
| waiting: quote-check | 1 h 07 min | 1% |
| waiting: the GM | 56 min | 1% |
| waiting: message-check | 37 min | 0% |
| waiting: subagent | 36 min | 0% |
| waiting: translation-check | 25 min | 0% |
| waiting: record-format | 23 min | 0% |
| waiting: measure-reader | 20 min | 0% |
| dispatching: record check | 11 min | 0% |
| waiting: spec-fidelity | 8 min | 0% |
| waiting: intro-check | 5 min | 0% |
| feature step | 5 min | 0% |
| edit | 4 min | 0% |
| waiting: spec-cycle | 1 min | 0% |
| waiting: general-purpose | 1 min | 0% |
| dispatching: spec review | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: spec-amend | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 6343 subagent tool call(s) (of 19148) are counted apart (0 by the subagent transcripts, 6154 by the hook's `by`, 189 by the agents' windows - an estimate; plan D30). The subagents' own work: 981 run(s), 14 h 32 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 17933 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (17933 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 50 h 56 min |
| make builder-checks | 19 h 34 min |
| make guard-messages | 50 min |
| make process-refs | 26 min |
| make apply-edits | 26 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| quote-check | 74 | clean 1, findings 61 |
| record-format | 65 | clean 2, findings 54 |
| source-reader | 58 | findings 42 |
| source-applicability | 51 | PASS 1, clean 2, findings 44 |
| spec-fidelity | 48 | BLOCKED 7, CLEAR 38, FAITHFUL 1 |
| translation-check | 44 | FAITHFUL 37 |
| round-arbiter | 9 | CLEAR 1, findings 7 |
| measure-reader | 8 | findings 9 |
| message-check | 6 | FAIL 5, PASS 2 |
| intro-check | 3 | clean 2, findings 1 |
| escalation-check | 2 | findings 2 |
| general-purpose | 2 | findings 1 |
| modal-form | 2 | clean 1, findings 1 |
| modal-triage | 2 | - |
| modal-research | 1 | findings 1 |
| spec-amend | 1 | FAITHFUL 1, findings 1 |
| spec-cycle | 1 | FAITHFUL 1 |
| spec-fidelity-verify | 1 | - |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | escalation-hooks | 4 |
| source-reader | 521c5b-adachi-1956-kinko-sosaku | 3 |
| quote-check | p9z-0434-q | 2 |
| quote-check | q-0342 | 2 |
| quote-check | q-0470 | 2 |
| record-format | q-0342 | 2 |
| record-format | q-0470 | 2 |
| source-applicability | key-bukka-kakiage-2-1842-ndl-2587574 | 2 |
| source-applicability | key-jawiki-sanka-seido | 2 |
| source-applicability | key-murakami-kajo-hiroshima-1853 | 2 |
| source-applicability | key-shen-bang-wanshu-zaji | 2 |
| source-applicability | key-xiamen-zhi | 2 |
| source-reader | 517f-sr-a | 2 |
| source-reader | key-bukka-kakiage-2-1842-ndl-2587574-whole | 2 |
| source-reader | p9-kowan-sr | 2 |
| spec-fidelity | plan-491-fast-tests-T65-a4adae92 | 2 |
| spec-fidelity | plan-498-standalone-tasks-T10-fb28bb90 | 2 |
| spec-fidelity | plan-522-lane-builder-followups-13-T22-79867ddb | 2 |
| spec-fidelity | plan-525-faster-promotions-T02-79867ddb | 2 |
| spec-fidelity | plan-525-faster-promotions-T04-a00c02e1 | 2 |
| spec-fidelity | plan-525-faster-promotions-T09-aee352d0 | 2 |
| translation-check | q-0342 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 6 recorded in commits, 7 returned
- reversals (A -> B -> A): 0
- check dispatches 298 over 10236 changed lines: cascade ratio 0.03
- tasks ticked: 9 of 10
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 9 (0.000) tagged of 9 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 9 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (10236 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-applicability | 47 | 1 h 08 min | 13543k | 357.1k | 0.005 | 1.3k |
| quote-check | 62 | 46 min | 11268k | 267.2k | 0.006 | 1.1k |
| record-format | 56 | 23 min | 7800k | 147.2k | 0.005 | 0.8k |
| spec-fidelity | 46 | 41 min | 7329k | 229.6k | 0.004 | 0.7k |
| source-reader | 42 | 44 min | 7046k | 252.6k | 0.004 | 0.7k |
| process-drift | 31 | 22 min | 3164k | 156.0k | 0.003 | 0.3k |
| process-format | 59 | 38 min | 2374k | 267.6k | 0.006 | 0.2k |
| translation-check | 37 | 9 min | 2324k | 50.4k | 0.004 | 0.2k |
| escalation-check | 2 | 3 min | 763k | 13.7k | 0.000 | 0.1k |
| modal-research | 1 | 1 min | 196k | 3.2k | 0.000 | 0.0k |
| intro-check | 3 | 1 min | 136k | 2.6k | 0.000 | 0.0k |
| message-check | 7 | 1 min | 111k | 9.5k | 0.001 | 0.0k |
| modal-form | 2 | 0 min | 54k | 1.1k | 0.000 | 0.0k |
| spec-fidelity-verify | 1 | 0 min | 11k | 0.8k | 0.000 | 0.0k |

This report took 13.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
