# Feature report - 385-approach-checklist

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 385's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## SC-001 and SC-002 - answered at the close (T11, D159)

**SC-001 (each task's time fell): yes, by kind.** Measured 2026-10-19 by `make where-time F=385 BY=tick` (each tick-to-tick
window, wall minutes). The first ranking rows took 75 min to 5 h each (T06 2 h 45, T07 4 h 30, T08 3 h, T09 75 min, T10 about
5 h, from their retro rows); the last four took 19-36 min (T32 22, T33 19, T34 with T143 36). Wording-only claim fixes fell to
5-7 min once T118 removed their plan review (T108 5, T130 5, T136 6, T123 6, T114 6); small tooling fixes 6-21 min (T116 21,
T117 8, T118 10, T121 7); engine fixes landed in pairs by `make land-batch` (T125 with T132 37 min). The overnight batches of
2026-10-19 morning ran 72-127 min for four to six tasks each. Two windows stand out and are not task time: T148's 353 min
holds the set-down and the GM's routing answer (amendment 11), and T122's 34 min the resolver the hour-35 arbiter withdrew.
Re-decides per task are in "Each task, split at its decision points" below; of T106-T148's plan reviews, seven tasks were
BLOCKED once (T116, T119, T139, T32, T34, T11; T122 twice, then narrowed by the hour-35 arbiter), each cleared on its next round.

**SC-002 (the checklist settled): yes.** The checklist (`docs/approach-checklist.md`, moved there by T11) last changed in
substance at T76 (2026-10-18, part A items 10 and 11); more than sixty retro rows since then, the last two (T34 and T148)
included, changed nothing in it. T11 moved it and made it every feature's (D157) without changing a word.

Written by `make feature-report F=385` from 20335 events (2026-10-17T14:53 to 2026-10-19T23:08 UTC), 650 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 25 h 00 min | 53% |
| idle (over an hour) | 11 h 57 min | - |
| other tool | 10 h 25 min | 22% |
| waiting: a background run | 2 h 41 min | 6% |
| waiting: subagent | 2 h 13 min | 5% |
| waiting: the GM | 1 h 53 min | 4% |
| dispatching: spec review | 43 min | 2% |
| waiting: quote-check | 39 min | 1% |
| waiting: modal-research | 31 min | 1% |
| test file | 27 min | 1% |
| spec-kit step | 18 min | 1% |
| waiting: modal-depiction | 16 min | 1% |
| dispatching: claims check | 15 min | 1% |
| quick test | 14 min | 1% |
| gate | 13 min | 0% |
| edit | 12 min | 0% |
| waiting: translation-check | 10 min | 0% |
| waiting: impl-drift | 9 min | 0% |
| waiting: modal-form | 8 min | 0% |
| waiting: round-arbiter | 8 min | 0% |
| waiting: spec-fidelity | 8 min | 0% |
| waiting: source-reader | 7 min | 0% |
| writing the spec | 6 min | 0% |
| dispatching: record check | 4 min | 0% |
| waiting: record-format | 3 min | 0% |
| waiting: modal-triage | 3 min | 0% |
| waiting: source-applicability | 2 min | 0% |
| dispatching: review check | 2 min | 0% |
| dispatching: round arbiter | 1 min | 0% |
| waiting: claims-triage | 1 min | 0% |
| waiting: intro-check | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 3257 subagent tool call(s) (of 8728) are counted apart (598 by the subagent transcripts, 2659 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 617 run(s), 17 h 14 min in all, much of it while the session waited or worked on.

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 4 h 53 min |
| make ledger-owed | 54 min |
| make cohort-landing | 40 min |
| make land-tooling | 31 min |
| make hooks-test | 28 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 245 | BLOCKED 51, CHANGES REQUIRED 2, CLEAR 155, FAITHFUL 1, NOT-REVIEWABLE 2, findings 1 |
| impl-drift | 79 | findings 70 |
| modal-depiction | 71 | clean 22, findings 38 |
| round-arbiter | 62 | BLOCKED 4, CHANGES REQUIRED 1, CLEAR 4, NEEDS-WORK 1, findings 48 |
| modal-form | 48 | clean 1, findings 41 |
| record-format | 36 | clean 4, findings 23 |
| modal-research | 34 | clean 2, findings 30 |
| quote-check | 31 | PASS 1, clean 2, findings 22 |
| modal-triage | 23 | findings 21 |
| claims-triage | 22 | empty bundle 1, findings 14 |
| glyph-check | 17 | NEEDS-WORK 2, PASS 4 |
| source-reader | 13 | findings 5 |
| general-purpose | 7 | findings 5 |
| translation-check | 5 | FAITHFUL 5 |
| source-applicability | 2 | findings 2 |
| intro-check | 1 | findings 1 |
| research-pass | 1 | - |

## Rounds per checked thing (two or more)

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-385-approach-checklist-blocks | 52 |
| impl-drift | claims-owed | 49 |
| claims-triage | claims-triage | 22 |
| modal-triage | modal-triage | 16 |
| quote-check | batch-1 | 16 |
| modal-depiction | modal-batch | 8 |
| modal-form | modal-choice-dikepond_split--0.6 | 7 |
| modal-triage | modal-triage-diagram-backlog | 7 |
| modal-form | modal-choice-dikepond_split--0.4 | 6 |
| modal-form | modal-choice-dikepond_split--0.7 | 6 |
| record-format | q-0043 | 6 |
| source-reader | key-wang-2021-qing-huabei-dishui-whole | 6 |
| quote-check | q-0246 | 5 |
| record-format | q-0018 | 5 |
| record-format | q-0081 | 5 |
| record-format | q-0246 | 5 |
| spec-fidelity | plan-385-approach-checklist-T104 | 5 |
| spec-fidelity | plan-385-approach-checklist-T122 | 5 |
| modal-depiction | modal-hamlet-fish-pond | 4 |
| modal-depiction | modal-hamlet-village-lane | 4 |
| modal-form | modal-choice-field_archetype--mulberry_dike_fishpond | 4 |
| modal-research | modal-choice-dikepond_split--0.4 | 4 |
| modal-research | modal-choice-dikepond_split--0.6 | 4 |
| modal-research | modal-choice-dikepond_split--0.7 | 4 |
| record-format | q-0196 | 4 |
| source-reader | key-wigmore-1892-servitudes-whole | 4 |
| spec-fidelity | plan-385-approach-checklist-T102 | 4 |
| spec-fidelity | plan-385-approach-checklist-T97 | 4 |
| spec-fidelity | plan-385-approach-checklist-T98 | 4 |
| modal-depiction | modal-hamlet-mulberry-dike | 3 |
| modal-depiction | modal-hamlet-wood-shed | 3 |
| modal-form | modal-choice-dikepond_split--0.3 | 3 |
| modal-form | modal-choice-dikepond_split--0.5 | 3 |
| modal-form | modal-choice-land_use_overlay--mulberry_fishpond | 3 |
| modal-form | modal-choice-pond_bank--planted | 3 |
| modal-form | modal-hamlet-pond-bank-tree | 3 |
| quote-check | q-0061 | 3 |
| record-format | q-0061 | 3 |
| spec-fidelity | plan-385-approach-checklist-T10 | 3 |
| spec-fidelity | plan-385-approach-checklist-T109 | 3 |
| spec-fidelity | plan-385-approach-checklist-T31 | 3 |
| spec-fidelity | plan-385-approach-checklist-T32 | 3 |
| spec-fidelity | plan-385-approach-checklist-T75 | 3 |
| spec-fidelity | plan-385-approach-checklist-T76 | 3 |
| spec-fidelity | plan-385-approach-checklist-T85 | 3 |
| spec-fidelity | plan-385-approach-checklist-T86 | 3 |
| spec-fidelity | plan-385-approach-checklist-T91 | 3 |
| spec-fidelity | plan-385-approach-checklist-T95 | 3 |
| general-purpose | claims-triage | 2 |
| general-purpose | modal-triage | 2 |
| impl-drift | claims-owed-t07r4 | 2 |
| impl-drift | claims-owed-t08r1 | 2 |
| impl-drift | claims-owed-t08r5 | 2 |
| impl-drift | claims-owed-t10r1 | 2 |
| modal-depiction | modal-choice-dike_crop--mulberry | 2 |
| modal-depiction | modal-choice-dikepond_split--0.4 | 2 |
| modal-depiction | modal-choice-dikepond_split--0.6 | 2 |
| modal-depiction | modal-choice-dikepond_split--0.7 | 2 |
| modal-depiction | modal-choice-field_archetype--mulberry_dike_fishpond | 2 |
| modal-depiction | modal-choice-land_use_overlay--mulberry_fishpond | 2 |
| modal-depiction | modal-choice-lane_skeleton--none | 2 |
| modal-depiction | modal-choice-lane_web--alleys | 2 |
| modal-depiction | modal-choice-lane_web--back_lane | 2 |
| modal-depiction | modal-choice-water_source_position--corner_NW | 2 |
| modal-depiction | modal-choice-water_source_position--corner_SE | 2 |
| modal-depiction | modal-choice-water_source_position--corner_SW | 2 |
| modal-depiction | modal-choice-water_source_position--mid_margin | 2 |
| modal-depiction | modal-hamlet-perimeter-dike | 2 |
| modal-form | modal-choice-pond_bank--bare | 2 |
| modal-form | modal-hamlet-fish-pond | 2 |
| modal-form | modal-hamlet-fruit-dike | 2 |
| modal-form | modal-hamlet-mulberry-dike | 2 |
| modal-research | modal-choice-dikepond_split--0.3 | 2 |
| modal-research | modal-choice-dikepond_split--0.5 | 2 |
| modal-research | modal-choice-field_archetype--mulberry_dike_fishpond | 2 |
| modal-research | modal-choice-land_use_overlay--mulberry_fishpond | 2 |
| modal-research | modal-choice-pond_bank--planted | 2 |
| modal-research | modal-hamlet-marsh | 2 |
| modal-research | modal-hamlet-mulberry-dike | 2 |
| modal-research | modal-hamlet-pond | 2 |
| modal-research | modal-hamlet-pond-bank-tree | 2 |
| quote-check | q-0014 | 2 |
| record-format | q-0014 | 2 |
| round-arbiter | arbiter-batch | 2 |
| spec-fidelity | plan-385-approach-checklist-T05 | 2 |
| spec-fidelity | plan-385-approach-checklist-T08 | 2 |
| spec-fidelity | plan-385-approach-checklist-T09 | 2 |
| spec-fidelity | plan-385-approach-checklist-T100 | 2 |
| spec-fidelity | plan-385-approach-checklist-T106 | 2 |
| spec-fidelity | plan-385-approach-checklist-T116 | 2 |
| spec-fidelity | plan-385-approach-checklist-T119 | 2 |
| spec-fidelity | plan-385-approach-checklist-T137 | 2 |
| spec-fidelity | plan-385-approach-checklist-T139 | 2 |
| spec-fidelity | plan-385-approach-checklist-T34 | 2 |
| spec-fidelity | plan-385-approach-checklist-T45 | 2 |
| spec-fidelity | plan-385-approach-checklist-T49 | 2 |
| spec-fidelity | plan-385-approach-checklist-T51 | 2 |
| spec-fidelity | plan-385-approach-checklist-T62 | 2 |
| spec-fidelity | plan-385-approach-checklist-T63 | 2 |
| spec-fidelity | plan-385-approach-checklist-T64 | 2 |
| spec-fidelity | plan-385-approach-checklist-T66 | 2 |
| spec-fidelity | plan-385-approach-checklist-T70 | 2 |
| spec-fidelity | plan-385-approach-checklist-T72 | 2 |
| spec-fidelity | plan-385-approach-checklist-T74 | 2 |
| spec-fidelity | plan-385-approach-checklist-T77 | 2 |
| spec-fidelity | plan-385-approach-checklist-T78 | 2 |
| spec-fidelity | plan-385-approach-checklist-T79 | 2 |
| spec-fidelity | plan-385-approach-checklist-T81 | 2 |
| spec-fidelity | plan-385-approach-checklist-T84 | 2 |
| spec-fidelity | plan-385-approach-checklist-T87 | 2 |
| spec-fidelity | plan-385-approach-checklist-T89 | 2 |
| spec-fidelity | plan-385-approach-checklist-T96 | 2 |
| spec-fidelity | plan-385-approach-checklist-blocks-T10-84b7f64e | 2 |

## Process signals

- gates: already-verified 2, green 18, red 15
- spec rounds: none recorded
- plan reviews BLOCKED: 155 recorded in commits, 51 returned
- reversals (A -> B -> A): 0
- check dispatches 337 over 15541 changed lines: cascade ratio 0.02
- tasks ticked: 117 of 119

## Tripwires (FR-010) - what fired, or would have

- 17:21 red-gate
- 18:07 round:impl-drift|claims-owed@3
- 22:36 round:impl-drift|claims-owed@4
- 22:48 round:impl-drift|claims-owed@5
- 22:51 round:impl-drift|claims-owed@6
- 03:44 round:impl-drift|claims-owed@7
- 03:44 round:quote-check|batch-1@3
- 03:46 round:modal-depiction|modal-batch@3
- 04:02 round:quote-check|batch-1@4
- 04:02 round:modal-depiction|modal-batch@4
- 09:23 round:impl-drift|claims-owed@8
- 09:35 round:impl-drift|claims-owed@9
- 09:37 round:impl-drift|claims-owed@10
- 11:57 round:impl-drift|claims-owed@11
- 14:05 round:record-format|q-0081@3
- 14:05 round:source-reader|key-wang-2021-qing-huabei-dishui-whole@3
- 14:25 round:modal-depiction|modal-hamlet-village-lane@3
- 16:10 round:quote-check|q-0061@3
- 16:11 round:record-format|q-0061@3
- 16:11 round:modal-form|modal-choice-pond_bank--planted@3
- 16:11 round:modal-form|modal-hamlet-pond-bank-tree@3
- 16:44 red-gate
- 16:45 red-gate
- 19:33 round:quote-check|batch-1@5
- 19:36 round:quote-check|batch-1@6
- 19:47 round:modal-form|modal-choice-dikepond_split--0.4@3
- 19:47 round:modal-form|modal-choice-dikepond_split--0.6@3
- 19:47 round:modal-form|modal-choice-dikepond_split--0.7@3
- 20:23 round:record-format|q-0018@3
- 20:23 round:quote-check|batch-1@7
- 20:23 round:quote-check|batch-1@8
- 20:23 round:modal-form|modal-choice-dikepond_split--0.4@4
- 20:26 round:record-format|q-0018@4
- 20:26 round:modal-form|modal-choice-dikepond_split--0.6@4
- 20:30 round:modal-form|modal-choice-dikepond_split--0.4@5
- 20:30 round:modal-form|modal-choice-dikepond_split--0.6@5
- 20:30 round:quote-check|batch-1@9
- 20:33 round:record-format|q-0018@5
- 20:33 round:modal-research|modal-choice-dikepond_split--0.4@3
- 20:33 round:modal-research|modal-choice-dikepond_split--0.6@3
- 20:33 round:modal-research|modal-choice-dikepond_split--0.7@3
- 20:43 round:modal-form|modal-choice-dikepond_split--0.3@3
- 20:43 round:modal-form|modal-choice-dikepond_split--0.4@6
- 20:43 round:modal-form|modal-choice-dikepond_split--0.5@3
- 20:43 round:modal-form|modal-choice-dikepond_split--0.6@6
- 20:49 round:modal-research|modal-choice-dikepond_split--0.4@4
- 20:50 round:modal-research|modal-choice-dikepond_split--0.6@4
- 20:50 round:modal-depiction|modal-hamlet-fish-pond@3
- 21:00 round:modal-form|modal-choice-dikepond_split--0.7@4
- 21:00 round:modal-form|modal-choice-field_archetype--mulberry_dike_fishpond@3
- 21:01 round:modal-research|modal-choice-dikepond_split--0.7@4
- 05:24 round:quote-check|q-0246@3
- 05:24 round:record-format|q-0246@3
- 05:28 round:impl-drift|claims-owed@12
- 05:28 round:modal-depiction|modal-batch@5
- 05:39 round:impl-drift|claims-owed@13
- 06:51 round:impl-drift|claims-owed@14
- 06:51 round:modal-depiction|modal-batch@6
- 06:59 round:impl-drift|claims-owed@15
- 07:01 round:impl-drift|claims-owed@16
- 07:32 round:impl-drift|claims-owed@17
- 07:39 round:impl-drift|claims-owed@18
- 07:41 round:impl-drift|claims-owed@19
- 07:56 round:impl-drift|claims-owed@20
- 08:53 round:impl-drift|claims-owed@21
- 09:04 round:impl-drift|claims-owed@22
- 09:05 round:impl-drift|claims-owed@23
- 09:23 round:impl-drift|claims-owed@24
- 09:58 round:impl-drift|claims-owed@25
- 10:13 round:impl-drift|claims-owed@26
- 10:16 round:impl-drift|claims-owed@27
- 10:17 round:impl-drift|claims-owed@28
- 10:41 round:quote-check|q-0246@4
- 10:41 round:record-format|q-0246@4
- 10:43 round:modal-depiction|modal-batch@7
- 10:43 round:impl-drift|claims-owed@29
- 11:01 round:impl-drift|claims-owed@30
- 11:07 round:impl-drift|claims-owed@31
- 12:03 round:impl-drift|claims-owed@32
- 12:14 round:impl-drift|claims-owed@33
- 14:41 round:quote-check|q-0246@5
- 14:41 round:record-format|q-0246@5
- 14:41 round:impl-drift|claims-owed@34
- 14:43 round:impl-drift|claims-owed@35
- 14:57 round:impl-drift|claims-owed@36
- 15:02 round:impl-drift|claims-owed@37
- 15:07 round:impl-drift|claims-owed@38
- 15:15 round:impl-drift|claims-owed@39
- 15:28 round:impl-drift|claims-owed@40
- 15:35 round:impl-drift|claims-owed@41
- 16:28 round:impl-drift|claims-owed@42
- 16:29 round:modal-depiction|modal-hamlet-village-lane@4
- 16:31 round:impl-drift|claims-owed@43
- 16:33 round:impl-drift|claims-owed@44
- 16:48 round:quote-check|batch-1@10
- 16:48 round:impl-drift|claims-owed@45
- 16:51 round:quote-check|batch-1@11
- 16:54 round:quote-check|batch-1@12
- 16:54 round:impl-drift|claims-owed@46
- 16:58 round:record-format|q-0043@3

## Each task, split at its decision points

In 1 part(s), 6472 bytes, cut at its rows (462 T555):

- `report/08-each-task-split-at-its-decision-points-1.md` (6472 bytes, rows T01 to T11)

## Each task's phases (plan D32)

In 4 part(s), 65839 bytes, cut at its rows (462 T555):

- `report/09-each-task-s-phases-plan-d32-1.md` (14841 bytes, rows T01 to T46)
- `report/09-each-task-s-phases-plan-d32-2.md` (17884 bytes, rows T47 to T09)
- `report/09-each-task-s-phases-plan-d32-3.md` (16336 bytes, rows T10 to T89)
- `report/09-each-task-s-phases-plan-d32-4.md` (17390 bytes, rows T85 to T148)

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

In 6 part(s), 88751 bytes, cut at its rows (462 T555):

- `report/10-each-task-s-decision-log-skeleton-plan-1.md` (18455 bytes, rows T01 to T08)
- `report/10-each-task-s-decision-log-skeleton-plan-2.md` (14308 bytes, rows T46 to T47)
- `report/10-each-task-s-decision-log-skeleton-plan-3.md` (14987 bytes, rows T47 to T09)
- `report/10-each-task-s-decision-log-skeleton-plan-4.md` (18315 bytes, rows T10 to T89)
- `report/10-each-task-s-decision-log-skeleton-plan-5.md` (19824 bytes, rows T85 to T132)
- `report/10-each-task-s-decision-log-skeleton-plan-6.md` (3582 bytes, rows T137 to T148)

## What each check cost, per changed line (15541 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 215 | 7 h 03 min | 26992k | 1140.6k | 0.014 | 1.7k |
| modal-depiction | 70 | 1 h 47 min | 21088k | 355.2k | 0.005 | 1.4k |
| impl-drift | 71 | 2 h 26 min | 19522k | 492.1k | 0.005 | 1.3k |
| modal-research | 32 | 1 h 01 min | 11374k | 228.9k | 0.002 | 0.7k |
| glyph-check | 6 | 35 min | 5868k | 105.6k | 0.000 | 0.4k |
| record-format | 27 | 24 min | 3602k | 111.7k | 0.002 | 0.2k |
| quote-check | 25 | 31 min | 2457k | 110.4k | 0.002 | 0.2k |
| modal-form | 42 | 26 min | 1321k | 129.1k | 0.003 | 0.1k |
| spec-fidelity-verify | 4 | 8 min | 1204k | 25.1k | 0.000 | 0.1k |
| source-reader | 5 | 7 min | 553k | 34.2k | 0.000 | 0.0k |
| source-applicability | 2 | 4 min | 262k | 14.0k | 0.000 | 0.0k |
| translation-check | 5 | 3 min | 119k | 13.6k | 0.000 | 0.0k |
| intro-check | 1 | 0 min | 16k | 0.4k | 0.000 | 0.0k |

This report took 34.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
