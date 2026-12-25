# Feature report - 508-money-boats-boatmen-fisheries

Written by `make feature-report F=508` from 43547 events (2026-12-22T18:38 to 2026-12-24T21:41 UTC), 166 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 508's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 53 h 30 min | 31% |
| waiting: source-reader | 34 h 03 min | 20% |
| thinking | 25 h 25 min | 15% |
| waiting: verdict-apply | 17 h 39 min | 10% |
| waiting: round-arbiter | 14 h 55 min | 9% |
| idle (over an hour) | 10 h 56 min | - |
| tests | 3 h 40 min | 2% |
| waiting: record-format | 3 h 16 min | 2% |
| review | 2 h 58 min | 2% |
| waiting: general-purpose | 2 h 36 min | 2% |
| waiting: quote-check | 2 h 15 min | 1% |
| waiting: source-applicability | 1 h 59 min | 1% |
| waiting: process-format | 1 h 32 min | 1% |
| waiting: intro-check | 1 h 20 min | 1% |
| docs | 1 h 17 min | 1% |
| feature step | 1 h 04 min | 1% |
| waiting: close-out-runner | 52 min | 1% |
| waiting: process-drift | 50 min | 0% |
| waiting: a background run | 25 min | 0% |
| waiting: translation-check | 16 min | 0% |
| waiting: the GM | 13 min | 0% |
| edit | 5 min | 0% |
| waiting: claims-triage | 4 min | 0% |
| waiting: research-pass | 1 min | 0% |
| writing the spec | 1 min | 0% |
| dispatching: spec review | 1 min | 0% |
| waiting: subagent | 1 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: spec-amend | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| waiting: spec-cycle | 0 min | 0% |

The session's own time above; its 9641 subagent tool call(s) (of 20878) are counted apart (0 by the subagent transcripts, 9448 by the hook's `by`, 193 by the agents' windows - an estimate; plan D30). The subagents' own work: 731 run(s), 31 h 36 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 14905 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (14905 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 64 h 51 min |
| make builder-checks | 24 h 06 min |
| make process-refs | 1 h 24 min |
| make apply-edits | 58 min |
| make reserve | 48 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 294 | clean 2, findings 261 |
| quote-check | 45 | clean 1, findings 33 |
| spec-fidelity | 39 | BLOCKED 5, CHANGES REQUIRED 6, CLEAR 20, FAITHFUL 3, findings 5 |
| record-format | 37 | clean 1, findings 32 |
| translation-check | 32 | FAITHFUL 32 |
| general-purpose | 29 | CHANGES REQUIRED 1, CLEAR 12, FAITHFUL 7, findings 28 |
| source-applicability | 23 | findings 18 |
| research-pass | 14 | findings 15 |
| round-arbiter | 14 | CLEAR 3, findings 9 |
| intro-check | 5 | clean 3, findings 2 |
| escalation-check | 4 | findings 3 |
| process-format | 4 | - |
| spec-fidelity-verify | 4 | CHANGES REQUIRED 3, FAITHFUL 1, findings 1 |
| verdict-apply | 4 | findings 4 |
| spec-amend | 3 | FAITHFUL 4, findings 6 |
| spec-cycle | 3 | BLOCKED 1, CLEAR 1, FAITHFUL 4 |
| process-drift | 2 | findings 2 |
| claims-triage | 1 | - |
| close-out-runner | 1 | - |
| impl-drift | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| quote-check | 0395 | 4 |
| record-format | 0395 | 4 |
| round-arbiter | arbiter-batch | 4 |
| source-reader | 508b-mogami-shuun-shiryo-1 | 4 |
| source-reader | 508b-osaka-shishi-1 | 3 |
| spec-fidelity | plan-502-lane-builder-followups-9-T27-a73ab23d | 3 |
| process-drift | process-claims-diagram-.worktrees-paperwork-close-out-502-T58 | 2 |
| quote-check | 508m-0401 | 2 |
| quote-check | 508n-0401 | 2 |
| quote-check | 508n-0402 | 2 |
| source-reader | 504b-s2e-shenbao-1880-09-13 | 2 |
| source-reader | 504b-s2e-shenbao-1882-05-12 | 2 |
| source-reader | 504b-s2e-shenbao-1892-07-19 | 2 |
| source-reader | 504b-s2e-williams-1863-chinese-commercial-guide | 2 |
| source-reader | 504b-s2e-zhifangdian-hanyang-ferrymen | 2 |
| source-reader | 504b-s2e-zhifangdian-tingzhou-ferrymen | 2 |
| source-reader | 506b-jin-ping-mei-cihua | 2 |
| source-reader | 506b-shenbao-1897-07-27 | 2 |
| source-reader | 506b-wang-huizu-shuangjietang-yongxun | 2 |
| source-reader | 508b-fushimi-choshi-1929-ndl | 2 |
| source-reader | 508b2-fushimi-choshi-1929-ndl | 2 |
| source-reader | 508b2-kyoto-oyakusho-oboegaki-ndl | 2 |
| source-reader | 508b2-tokyo-shishiko-kowan-3-ndl | 2 |
| source-reader | 508b2-umetsu-mogami-suiun | 2 |
| source-reader | 508c-koji-ruien-897690-ndl | 2 |
| source-reader | 508c-kujukuri-amimoto-chronicle-ndl-1216587 | 2 |
| source-reader | 508c-shirakawabe-2023-hiryo | 2 |
| source-reader | 508c-shoshiki-shirabe-32-ndl-2548857 | 2 |
| source-reader | 508c-uchiura-gyomin-shiryo-1884975 | 2 |
| source-reader | 508m-furuse-sr | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 5 returned
- reversals (A -> B -> A): 0
- check dispatches 437 over 157625 changed lines: cascade ratio 0.00
- tasks ticked: 10 of 11
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 10 (0.000) tagged of 10 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 10 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T10 | 3 min | 0 min | 3 min | 0 | 3 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T10 | 21:41-21:44 | the tick or the last event | 0 | 0 | 0 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T10 | 21:41 | started (`make task-start`) | |
| T10 | 21:44 | ticked | |

## What each check cost, per changed line (157625 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-reader | 257 | 4 h 44 min | 38295k | 1701.7k | 0.002 | 0.2k |
| spec-fidelity | 40 | 1 h 29 min | 13873k | 331.4k | 0.000 | 0.1k |
| quote-check | 32 | 47 min | 9663k | 279.3k | 0.000 | 0.1k |
| source-applicability | 21 | 51 min | 7594k | 217.4k | 0.000 | 0.0k |
| record-format | 33 | 29 min | 5419k | 155.2k | 0.000 | 0.0k |
| spec-fidelity-verify | 9 | 12 min | 2367k | 63.3k | 0.000 | 0.0k |
| translation-check | 32 | 20 min | 2122k | 88.0k | 0.000 | 0.0k |
| escalation-check | 4 | 10 min | 1258k | 34.6k | 0.000 | 0.0k |
| process-format | 20 | 12 min | 813k | 83.9k | 0.000 | 0.0k |
| process-drift | 6 | 4 min | 533k | 28.7k | 0.000 | 0.0k |
| intro-check | 5 | 1 min | 142k | 7.6k | 0.000 | 0.0k |
| impl-drift | 1 | 0 min | 43k | 2.9k | 0.000 | 0.0k |

This report took 148.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
