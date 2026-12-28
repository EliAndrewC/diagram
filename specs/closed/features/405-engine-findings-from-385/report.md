# Feature report - 405-engine-findings-from-385

Written by `make feature-report F=405` from 12710 events (2026-10-19T23:09 to 2026-10-25T02:25 UTC), 385 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 405's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 79 h 59 min | - |
| thinking | 26 h 09 min | 58% |
| other tool | 12 h 24 min | 27% |
| waiting: subagent | 2 h 18 min | 5% |
| waiting: the GM | 1 h 14 min | 3% |
| waiting: a background run | 33 min | 1% |
| waiting: modal-depiction | 33 min | 1% |
| waiting: research-pass | 25 min | 1% |
| test file | 22 min | 1% |
| dispatching: spec review | 17 min | 1% |
| dispatching: claims check | 17 min | 1% |
| waiting: source-applicability | 10 min | 0% |
| edit | 7 min | 0% |
| waiting: quote-check | 7 min | 0% |
| writing the spec | 5 min | 0% |
| waiting: impl-drift | 4 min | 0% |
| waiting: record-format | 3 min | 0% |
| waiting: claims-triage | 3 min | 0% |
| waiting: source-reader | 3 min | 0% |
| quick test | 2 min | 0% |
| waiting: modal-triage | 2 min | 0% |
| waiting: round-arbiter | 2 min | 0% |
| gate | 1 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| waiting: translation-check | 1 min | 0% |
| waiting: intro-check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |
| spec-kit step | 0 min | 0% |

The session's own time above; its 1770 subagent tool call(s) (of 5457) are counted apart (0 by the subagent transcripts, 1741 by the hook's `by`, 29 by the agents' windows - an estimate; plan D30). The subagents' own work: 391 run(s), 8 h 34 min in all, much of it while the session waited or worked on.

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 6 h 27 min |
| make land | 50 min |
| make ledger-owed | 43 min |
| make cohort | 25 min |
| make task-start | 10 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 121 | BLOCKED 14, CHANGES REQUIRED 1, CLEAR 100 |
| impl-drift | 113 | findings 103 |
| claims-triage | 46 | findings 24 |
| quote-check | 21 | clean 2, findings 17 |
| record-format | 21 | PASS 1, findings 18 |
| modal-depiction | 18 | clean 9, findings 7 |
| round-arbiter | 14 | BLOCKED 1, CHANGES REQUIRED 1, CLEAR 2, findings 8 |
| source-reader | 14 | clean 3, findings 11 |
| modal-triage | 7 | findings 7 |
| source-applicability | 7 | findings 7 |
| research-pass | 4 | findings 3 |
| translation-check | 3 | FAITHFUL 3 |
| general-purpose | 1 | findings 1 |
| intro-check | 1 | findings 1 |
| spec-fidelity-verify | 1 | FAITHFUL 1, findings 1 |

## Rounds per checked thing (two or more)

| check | subject | rounds |
|---|---|---|
| impl-drift | claims-owed | 69 |
| claims-triage | claims-triage | 46 |
| modal-triage | modal-triage-diagram-backlog-pages | 7 |
| modal-depiction | modal-batch | 6 |
| record-format | q-0246 | 4 |
| quote-check | q-0246 | 3 |
| spec-fidelity | plan-405-engine-findings-from-385-T26 | 3 |
| impl-drift | claims-owed-b10b | 2 |
| impl-drift | claims-owed-b7c | 2 |
| impl-drift | claims-owed-b9e | 2 |
| modal-depiction | modal-hamlet-village-lane | 2 |
| modal-depiction | modal-sheet-road | 2 |
| quote-check | batch-1 | 2 |
| quote-check | p405-0196 | 2 |
| quote-check | q-0014 | 2 |
| quote-check | q-0084 | 2 |
| quote-check | q-0284 | 2 |
| quote-check | q-0285 | 2 |
| record-format | q-0014 | 2 |
| record-format | q-0081 | 2 |
| record-format | q-0084 | 2 |
| record-format | q-0196 | 2 |
| record-format | q-0284 | 2 |
| record-format | q-0285 | 2 |
| source-applicability | key-mencius-14-21-chinakongzi | 2 |
| source-applicability | key-tang-code-juan26-wikisource | 2 |
| source-reader | key-buck-1930-farm-economy-whole | 2 |
| source-reader | key-miyashiro-hyakken-honmura-shiryo-whole | 2 |
| source-reader | key-ushijima-2020-manchu-whole | 2 |
| spec-fidelity | plan-385-approach-checklist-T11 | 2 |
| spec-fidelity | plan-405-engine-findings-from-385-T12 | 2 |
| spec-fidelity | plan-405-engine-findings-from-385-blocks-plan-9de1422c | 2 |
| translation-check | q-0285 | 2 |

## Process signals

- gates: already-verified 1, green 22, red 5
- spec rounds: none recorded
- plan reviews BLOCKED: 108 recorded in commits, 14 returned
- reversals (A -> B -> A): 0
- check dispatches 198 over 13272 changed lines: cascade ratio 0.01
- tasks ticked: 130 of 167

## Tripwires (FR-010) - what fired, or would have

- 03:30 round:impl-drift|claims-owed@3
- 03:34 round:impl-drift|claims-owed@4
- 03:37 round:impl-drift|claims-owed@5
- 04:47 round:impl-drift|claims-owed@6
- 11:31 round:impl-drift|claims-owed@7
- 12:02 round:impl-drift|claims-owed@8
- 12:33 round:impl-drift|claims-owed@9
- 13:03 round:impl-drift|claims-owed@10
- 13:35 round:impl-drift|claims-owed@11
- 13:55 round:impl-drift|claims-owed@12
- 14:03 round:impl-drift|claims-owed@13
- 14:24 round:impl-drift|claims-owed@14
- 14:30 round:impl-drift|claims-owed@15
- 14:44 round:impl-drift|claims-owed@16
- 14:55 round:impl-drift|claims-owed@17
- 14:57 round:impl-drift|claims-owed@18
- 14:59 round:impl-drift|claims-owed@19
- 15:13 round:impl-drift|claims-owed@20
- 04:31 round:impl-drift|claims-owed@21
- 04:34 round:impl-drift|claims-owed@22
- 08:45 round:impl-drift|claims-owed@23
- 09:10 round:impl-drift|claims-owed@24
- 09:29 round:impl-drift|claims-owed@25
- 09:32 round:impl-drift|claims-owed@26
- 09:34 round:impl-drift|claims-owed@27
- 09:36 round:impl-drift|claims-owed@28
- 09:41 round:impl-drift|claims-owed@29
- 09:48 round:impl-drift|claims-owed@30
- 09:53 round:impl-drift|claims-owed@31
- 09:59 round:impl-drift|claims-owed@32
- 10:07 round:impl-drift|claims-owed@33
- 10:09 round:impl-drift|claims-owed@34
- 10:21 round:impl-drift|claims-owed@35
- 10:22 round:impl-drift|claims-owed@36
- 10:24 round:impl-drift|claims-owed@37
- 12:57 round:impl-drift|claims-owed@38
- 13:09 round:impl-drift|claims-owed@39
- 13:18 round:impl-drift|claims-owed@40
- 13:26 round:modal-depiction|modal-batch@3
- 13:27 round:impl-drift|claims-owed@41
- 13:28 round:modal-depiction|modal-batch@4
- 13:30 round:impl-drift|claims-owed@42
- 13:33 round:impl-drift|claims-owed@43
- 14:07 round:impl-drift|claims-owed@44
- 14:29 round:impl-drift|claims-owed@45
- 14:53 round:impl-drift|claims-owed@46
- 15:05 round:impl-drift|claims-owed@47
- 15:09 round:record-format|q-0246@3
- 15:20 round:impl-drift|claims-owed@48
- 15:27 round:modal-depiction|modal-batch@5
- 15:30 round:modal-depiction|modal-batch@6
- 16:04 round:impl-drift|claims-owed@49
- 05:18 round:impl-drift|claims-owed@50
- 05:33 round:impl-drift|claims-owed@51
- 09:43 round:impl-drift|claims-owed@52
- 09:57 round:impl-drift|claims-owed@53
- 10:07 round:impl-drift|claims-owed@54
- 11:31 round:impl-drift|claims-owed@55
- 11:34 round:impl-drift|claims-owed@56
- 11:39 round:impl-drift|claims-owed@57
- 11:46 round:impl-drift|claims-owed@58
- 13:58 round:impl-drift|claims-owed@59
- 14:02 round:impl-drift|claims-owed@60
- 00:05 round:impl-drift|claims-owed@61
- 00:07 round:impl-drift|claims-owed@62

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T12 | 34 min | 25 min | 8 min | 6 | 2, 2, 0, 4, 16, 2, 8 |
| T32 | 27 min | 24 min | 3 min | 2 | 4, 20, 3 |
| T14 | 38 min | 11 min | 26 min | 2 | 6, 5, 26 |
| T36 | 24 min | 23 min | 1 min | 3 | 4, 4, 15, 1 |
| T11 | 35 min | 22 min | 14 min | 2 | 2, 20, 14 |
| T43 | 14 min | 12 min | 2 min | 4 | 3, 3, 0, 6, 2 |
| T19 | 12 min | 2 min | 10 min | 1 | 2, 10 |
| T48 | 5 min | 3 min | 2 min | 1 | 3, 2 |
| T13 | 9 min | 2 min | 7 min | 1 | 2, 7 |
| T50 | 6 min | 3 min | 3 min | 1 | 3, 3 |
| T49 | 8 min | 1 min | 6 min | 1 | 1, 6 |
| T52 | 3 min | 2 min | 1 min | 1 | 2, 1 |
| T53 | 3 min | 1 min | 2 min | 1 | 1, 2 |
| T17 | 48 min | 43 min | 4 min | 6 | 1, 26, 2, 3, 2, 9, 4 |
| T29 | 10 min | 8 min | 2 min | 3 | 6, 1, 1, 2 |
| T62 | 9 min | 2 min | 7 min | 1 | 2, 7 |
| T72 | 21 min | 11 min | 10 min | 2 | 7, 4, 10 |
| T64 | 17 min | 7 min | 10 min | 2 | 3, 4, 10 |
| T55 | 26 min | 17 min | 8 min | 1 | 17, 8 |
| T74 | 30 min | 19 min | 11 min | 5 | 7, 2, 7, 2, 1, 11 |
| T81 | 38 min | 14 min | 24 min | 2 | 6, 8, 24 |
| T82 | 37 min | 13 min | 24 min | 2 | 4, 8, 24 |
| T20 | 35 min | 11 min | 24 min | 2 | 2, 8, 24 |
| T54 | 1 h 04 min | 54 min | 10 min | 5 | 3, 7, 20, 4, 21, 10 |
| T83 | 1 h 04 min | 54 min | 10 min | 5 | 2, 7, 20, 4, 21, 10 |
| T84 | 1 h 04 min | 54 min | 10 min | 5 | 2, 7, 20, 4, 21, 10 |
| T85 | 1 h 04 min | 54 min | 10 min | 5 | 2, 7, 20, 4, 21, 10 |
| T87 | 1 h 04 min | 54 min | 10 min | 5 | 2, 7, 20, 4, 21, 10 |
| T90 | 33 min | 23 min | 10 min | 2 | 1, 21, 10 |
| T18 | 55 min | 39 min | 15 min | 3 | 6, 5, 28, 15 |
| T86 | 55 min | 39 min | 15 min | 3 | 6, 5, 28, 15 |
| T89 | 55 min | 39 min | 15 min | 3 | 6, 5, 28, 15 |
| T22 | 55 min | 39 min | 15 min | 3 | 6, 5, 28, 15 |
| T23 | 55 min | 39 min | 15 min | 3 | 6, 5, 28, 15 |
| T95 | 54 min | 36 min | 18 min | 6 | 1, 10, 6, 6, 10, 4, 18 |
| T96 | 54 min | 36 min | 18 min | 6 | 1, 10, 6, 6, 10, 4, 18 |
| T97 | 54 min | 36 min | 18 min | 6 | 1, 10, 6, 6, 10, 4, 18 |
| T100 | 54 min | 36 min | 18 min | 6 | 1, 10, 6, 6, 10, 4, 18 |
| T26 | 67 h 23 min | 67 h 07 min | 16 min | 64 | 1, 11, 12, 6, 4, 24, 24, 475, 5, 6, 25, 226, 15, 13, 19, 11, 6, 2, 4, 5, 8, 13, 120, 22, 8, 8, 12, 9, 9, 24, 17, 11, 11, 7, 16, 13, 14, 15, 6, 3, 8, 13, 14, 3, 16, 9, 2, 7, 682, 4, 5, 49, 17, 6, 242, 18, 10, 1523, 14, 102, 26, 7, 7, 6, 16 |
| T103 | 30 min | 29 min | 1 min | 4 | 1, 11, 12, 6, 1 |
| T105 | 16 min | 1 min | 15 min | 1 | 1, 15 |
| T10 | 18 min | 1 min | 17 min | 1 | 1, 17 |
| T67 | 21 min | 1 min | 20 min | 1 | 1, 20 |
| T107 | 1 h 01 min | 45 min | 15 min | 3 | 35, 5, 6, 15 |
| T91 | 24 min | 18 min | 7 min | 2 | 2, 15, 7 |
| T113 | 8 min | 1 min | 7 min | 1 | 1, 7 |
| T93 | 4 min | 1 min | 3 min | 1 | 1, 3 |
| T115 | 10 min | 1 min | 9 min | 1 | 1, 9 |
| T116 | 12 min | 9 min | 2 min | 3 | 1, 6, 2, 2 |
| T117 | 4 min | 1 min | 2 min | 1 | 1, 2 |
| T118 | 20 min | 10 min | 10 min | 2 | 2, 8, 10 |
| T108 | 13 min | 2 min | 12 min | 1 | 2, 12 |
| T120 | 7 min | 2 min | 5 min | 1 | 2, 5 |
| T102 | 4 min | 1 min | 3 min | 1 | 1, 3 |
| T99 | 3 min | 1 min | 2 min | 1 | 1, 2 |
| T09 | 53 min | 34 min | 19 min | 4 | 4, 12, 9, 9, 19 |
| T114 | 28 min | 18 min | 10 min | 2 | 1, 17, 10 |
| T126 | 11 min | 2 min | 10 min | 1 | 2, 10 |
| T70 | 1 min | 0 min | 1 min | 0 | 1 |
| T119 | 17 min | 11 min | 7 min | 2 | 3, 7, 7 |
| T128 | 9 min | 2 min | 7 min | 1 | 2, 7 |
| T121 | 14 min | 4 min | 9 min | 1 | 4, 9 |
| T124 | 13 min | 3 min | 9 min | 1 | 3, 9 |
| T127 | 58 h 55 min (open) | 57 h 00 min | 1 h 54 min | 31 | 4, 6, 3, 8, 13, 14, 3, 16, 9, 2, 7, 682, 4, 5, 49, 17, 6, 242, 18, 10, 1523, 14, 102, 26, 7, 7, 6, 566, 28, 2, 24, 114 |
| T110 | 1 min | 0 min | 1 min | 0 | 1 |
| T130 | 14 min | 6 min | 7 min | 2 | 3, 3, 7 |
| T129 | 15 min | 12 min | 3 min | 3 | 3, 2, 7, 3 |
| T133 | 5 min | 1 min | 4 min | 1 | 1, 4 |
| T134 | 34 min | 25 min | 9 min | 3 | 3, 17, 6, 9 |
| T07 | 1 h 09 min | 41 min | 28 min | 3 | 13, 18, 10, 28 |
| T135 | 23 min | 15 min | 8 min | 2 | 1, 14, 8 |
| T106 | 6 h 39 min (open) | 4 h 45 min | 1 h 54 min | 4 | 231, 28, 2, 24, 114 |
| T138 | 24 min | 3 min | 21 min | 2 | 1, 2, 21 |

## Each task's phases (plan D32)

In 3 part(s), 34911 bytes, cut at its rows (462 T555):

- `report/08-each-task-s-phases-plan-d32-1.md` (14753 bytes, rows T12 to T100)
- `report/08-each-task-s-phases-plan-d32-2.md` (19570 bytes, rows T26 to T135)
- `report/08-each-task-s-phases-plan-d32-3.md` (996 bytes, rows T106 to T138)

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

In 3 part(s), 57264 bytes, cut at its rows (462 T555):

- `report/09-each-task-s-decision-log-skeleton-plan-1.md` (19937 bytes, rows T12 to T100)
- `report/09-each-task-s-decision-log-skeleton-plan-2.md` (19791 bytes, rows T26 to T117)
- `report/09-each-task-s-decision-log-skeleton-plan-3.md` (17824 bytes, rows T118 to T138)

## What each check cost, per changed line (13272 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| impl-drift | 121 | 3 h 10 min | 17843k | 681.2k | 0.009 | 1.3k |
| spec-fidelity | 117 | 2 h 59 min | 9607k | 509.4k | 0.009 | 0.7k |
| spec-fidelity-verify | 2 | 1 min | 78k | 7.3k | 0.000 | 0.0k |

This report took 12.8 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
