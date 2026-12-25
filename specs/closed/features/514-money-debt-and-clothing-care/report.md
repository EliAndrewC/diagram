# Feature report - 514-money-debt-and-clothing-care

Written by `make feature-report F=514` from 34256 events (2026-12-23T10:55 to 2026-12-25T18:58 UTC), 112 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 514's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 39 h 31 min | 42% |
| idle (over an hour) | 29 h 10 min | - |
| thinking | 14 h 05 min | 15% |
| waiting: source-reader | 6 h 09 min | 7% |
| waiting: source-applicability | 5 h 37 min | 6% |
| waiting: a background run | 5 h 22 min | 6% |
| waiting: quote-check | 4 h 49 min | 5% |
| review | 4 h 07 min | 4% |
| tests | 3 h 22 min | 4% |
| waiting: record-format | 2 h 34 min | 3% |
| docs | 2 h 32 min | 3% |
| waiting: translation-check | 1 h 40 min | 2% |
| waiting: message-check | 1 h 20 min | 1% |
| waiting: round-arbiter | 51 min | 1% |
| waiting: escalation-check | 14 min | 0% |
| waiting: the GM | 12 min | 0% |
| waiting: impl-drift | 9 min | 0% |
| waiting: modal-research | 8 min | 0% |
| edit | 8 min | 0% |
| waiting: modal-depiction | 7 min | 0% |
| waiting: intro-check | 6 min | 0% |
| waiting: measure-reader | 6 min | 0% |
| waiting: modal-form | 6 min | 0% |
| dispatching: record check | 2 min | 0% |
| feature step | 2 min | 0% |
| waiting: subagent | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 7392 subagent tool call(s) (of 16175) are counted apart (0 by the subagent transcripts, 7340 by the hook's `by`, 52 by the agents' windows - an estimate; plan D30). The subagents' own work: 788 run(s), 12 h 02 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 13206 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (13206 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 33 h 55 min |
| make builder-checks | 9 h 22 min |
| make guard-messages | 2 h 44 min |
| make apply-edits | 1 h 15 min |
| make archive | 21 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 140 | clean 1, findings 107 |
| quote-check | 112 | PASS 2, clean 4, findings 91 |
| record-format | 104 | clean 1, findings 89 |
| translation-check | 77 | FAITHFUL 69 |
| source-applicability | 48 | PASS 1, findings 47 |
| spec-fidelity | 25 | BLOCKED 6, CLEAR 16, findings 1 |
| message-check | 21 | FAIL 13, PASS 9 |
| round-arbiter | 16 | CLEAR 3, findings 11 |
| intro-check | 6 | clean 2, findings 4 |
| modal-form | 4 | clean 1, findings 2 |
| escalation-check | 3 | findings 3 |
| modal-research | 3 | clean 1, findings 2 |
| impl-drift | 2 | findings 2 |
| web-fetch | 2 | - |
| general-purpose | 1 | findings 1 |
| measure-reader | 1 | findings 1 |
| modal-depiction | 1 | findings 1 |
| spec-amend | 1 | FAITHFUL 1, findings 1 |
| spec-cycle | 1 | FAITHFUL 1 |
| spec-fidelity-verify | 1 | FAITHFUL 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | finished-run-hooks | 7 |
| message-check | escalation-hooks | 4 |
| quote-check | q-0578 | 3 |
| impl-drift | claims-src-audit-sun-rs-small-building-ft-small-roofed-thing-height-diagram-.worktrees-pages11 | 2 |
| message-check | gate-hooks | 2 |
| message-check | make-only-hooks | 2 |
| message-check | repo-safety-hooks | 2 |
| message-check | source-block-hooks | 2 |
| quote-check | 514a-0502 | 2 |
| quote-check | 514a-0504 | 2 |
| quote-check | 514c-r3-0477-qc | 2 |
| quote-check | 514c-r3-0485-qc | 2 |
| quote-check | 514c-r3-0486-qc | 2 |
| quote-check | 514e-0493 | 2 |
| quote-check | 514e-0515 | 2 |
| quote-check | q-0257 | 2 |
| quote-check | q-0260 | 2 |
| quote-check | q-0526 | 2 |
| record-format | q-0257 | 2 |
| record-format | q-0369 | 2 |
| record-format | q-0425 | 2 |
| source-applicability | key-dongjing-menghualu-juan4 | 2 |
| source-applicability | key-kobayashi-2017-kahei-shi | 2 |
| source-reader | 514c-r2w-jin-ping-mei-cihua-sr | 2 |
| source-reader | 514d-0261-s6 | 2 |
| source-reader | 514d-0476-s6 | 2 |
| source-reader | 514d-0496 | 2 |
| source-reader | 514e-chikkyo-sr | 2 |
| source-reader | 514e-inari-sr | 2 |
| source-reader | 514e-morisada-sr | 2 |
| source-reader | 514e8-chikkyo-yohitsu-ndl | 2 |
| source-reader | 514e8-edo-gaol-accounts-ndl | 2 |
| source-reader | 514e8-gokyo-taizai-kiroku-ndl-1917615 | 2 |
| source-reader | 514e8-shichu-torishimari-ndl-2588427 | 2 |
| source-reader | 518c-t08-leichao-sr | 2 |
| source-reader | key-kumazawa-1985-shimogoe-whole | 2 |
| spec-fidelity | plan-498-standalone-tasks-T32-a4adae92 | 2 |
| translation-check | 514c-r3-0477-tc | 2 |
| translation-check | 514c-r3-0485-tc | 2 |
| translation-check | 514c-r3-0486-tc | 2 |
| translation-check | 514d-0502 | 2 |
| translation-check | q-0257 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 6 returned
- reversals (A -> B -> A): 0
- check dispatches 497 over 206276 changed lines: cascade ratio 0.00
- tasks ticked: 9 of 10
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 9 (0.000) tagged of 9 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 9 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 03:40 round:quote-check|q-0578@3

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T09 | 0 min | 0 min | 0 min | 0 | 0 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T09 | 00:41-00:41 | the tick or the last event | 4 | 0 | 0 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T09 | 00:41 | started (`make task-start`) | |
| T09 | 00:41 | ticked | |

## What each check cost, per changed line (206276 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 98 | 1 h 48 min | 31733k | 695.2k | 0.000 | 0.2k |
| source-reader | 108 | 2 h 21 min | 27945k | 921.9k | 0.001 | 0.1k |
| record-format | 90 | 57 min | 17085k | 346.4k | 0.000 | 0.1k |
| source-applicability | 48 | 1 h 39 min | 16084k | 486.2k | 0.000 | 0.1k |
| translation-check | 69 | 23 min | 4127k | 140.8k | 0.000 | 0.0k |
| spec-fidelity | 23 | 16 min | 1551k | 101.3k | 0.000 | 0.0k |
| modal-research | 3 | 3 min | 1535k | 15.5k | 0.000 | 0.0k |
| process-drift | 17 | 13 min | 1440k | 91.1k | 0.000 | 0.0k |
| process-format | 25 | 19 min | 1077k | 140.9k | 0.000 | 0.0k |
| escalation-check | 3 | 3 min | 414k | 12.8k | 0.000 | 0.0k |
| intro-check | 6 | 2 min | 397k | 8.1k | 0.000 | 0.0k |
| message-check | 22 | 5 min | 287k | 37.4k | 0.000 | 0.0k |
| modal-form | 4 | 1 min | 198k | 6.4k | 0.000 | 0.0k |
| impl-drift | 2 | 0 min | 107k | 2.8k | 0.000 | 0.0k |
| modal-depiction | 1 | 0 min | 60k | 1.6k | 0.000 | 0.0k |
| spec-fidelity-verify | 1 | 0 min | 10k | 0.7k | 0.000 | 0.0k |

This report took 121.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
