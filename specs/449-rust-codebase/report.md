# Feature report - 449-rust-codebase

Written by `make feature-report F=449` from 159432 events (2026-11-08T02:31 to 2026-12-06T14:40 UTC), 627 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 449's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes is cut at its table's rows into parts of at most 65536 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 444 h 26 min | - |
| thinking | 85 h 00 min | 32% |
| waiting: a background run | 56 h 42 min | 22% |
| waiting: general-purpose | 44 h 55 min | 17% |
| other tool | 24 h 43 min | 9% |
| waiting: spec-fidelity | 13 h 25 min | 5% |
| waiting: the GM | 9 h 41 min | 4% |
| waiting: subagent | 6 h 29 min | 2% |
| review | 2 h 47 min | 1% |
| waiting: round-arbiter | 2 h 37 min | 1% |
| waiting: quote-check | 2 h 06 min | 1% |
| waiting: record-format | 1 h 45 min | 1% |
| waiting: modal-research | 1 h 30 min | 1% |
| waiting: source-applicability | 1 h 21 min | 1% |
| waiting: impl-drift | 1 h 17 min | 0% |
| spec-kit step | 1 h 00 min | 0% |
| waiting: source-reader | 56 min | 0% |
| waiting: modal-triage | 44 min | 0% |
| waiting: escalation-check | 40 min | 0% |
| waiting: translation-check | 31 min | 0% |
| docs | 28 min | 0% |
| waiting: modal-depiction | 27 min | 0% |
| test file | 21 min | 0% |
| waiting: work-budget | 19 min | 0% |
| writing the spec | 18 min | 0% |
| waiting: research-pass | 17 min | 0% |
| edit | 14 min | 0% |
| gate | 13 min | 0% |
| dispatching: record check | 12 min | 0% |
| waiting: size-audit | 11 min | 0% |
| waiting: spec-fidelity-verify | 11 min | 0% |
| waiting: modal-form | 8 min | 0% |
| waiting: glyph-check | 8 min | 0% |
| land | 7 min | 0% |
| waiting: fork | 5 min | 0% |
| waiting: claims-triage | 4 min | 0% |
| dispatching: spec review | 4 min | 0% |
| waiting: Explore | 4 min | 0% |
| dispatching: claims check | 2 min | 0% |
| tests | 1 min | 0% |
| dispatching: review check | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: intro-check | 0 min | 0% |
| quick test | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 59247 subagent tool call(s) (of 74378) are counted apart (0 by the subagent transcripts, 59218 by the hook's `by`, 29 by the agents' windows - an estimate; plan D30). The subagents' own work: 3530 run(s), 244 h 18 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 118085 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (65441 bytes, rows - to T194)
- `report/02-the-critical-path-and-what-was-spent-2.md` (52932 bytes, rows T185 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 18 h 19 min |
| make format | 2 h 03 min |
| make ledger-owed | 1 h 02 min |
| make hooks-test | 55 min |
| make apply-edits | 40 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 555 | BLOCKED 153, CHANGES REQUIRED 3, CLEAR 362, NOT-REVIEWABLE 19, findings 1 |
| impl-drift | 409 | findings 235 |
| record-format | 344 | clean 9, findings 246 |
| quote-check | 307 | clean 18, findings 202 |
| source-reader | 304 | clean 16, findings 171 |
| general-purpose | 293 | BLOCKED 4, CLEAR 114, FAITHFUL 1, NEEDS-WORK 14, NOT-REVIEWABLE 5, PASS 23, clean 17, findings 391 |
| source-applicability | 182 | clean 14, findings 112 |
| round-arbiter | 151 | CLEAR 11, NEEDS-WORK 1, PASS 2, clean 2, findings 110 |
| modal-depiction | 119 | clean 28, findings 33 |
| translation-check | 115 | FAITHFUL 87, findings 1 |
| claims-triage | 94 | findings 30 |
| modal-form | 94 | clean 11, findings 29 |
| building-review | 83 | NEEDS-WORK 12, NOT-REVIEWABLE 2, PASS 20 |
| modal-research | 82 | clean 12, findings 39 |
| modal-triage | 81 | findings 72 |
| glyph-check | 70 | NEEDS-WORK 3, NOT-REVIEWABLE 1, PASS 24 |
| escalation-check | 62 | CLEAR 1, findings 55 |
| research-pass | 34 | findings 13 |
| size-audit | 32 | NEEDS-WORK 5, PASS 10 |
| work-budget | 17 | findings 17 |
| fork | 7 | findings 5 |
| Explore | 4 | findings 1 |
| intro-check | 4 | findings 3 |
| message-check | 3 | - |

## Rounds per checked thing (two or more)

In 1 part(s), 25329 bytes, cut at its rows (462 T555):

- `report/05-rounds-per-checked-thing-two-or-more-1.md` (25329 bytes, rows impl-drift to work-budget)

## Process signals

- gates: already-verified 1, green 57, red 20
- spec rounds: none recorded
- plan reviews BLOCKED: 238 recorded in commits, 153 returned
- reversals (A -> B -> A): 18 - commands.rs 11:02; close_check.py 16:45; claims-ports.json 08:01; make_only_hooks.rs 15:07; Makefile 21:14; Makefile 00:43; set_down_hooks.rs 11:24; check_bundle_hooks.rs 11:29
- check dispatches 2145 over 517261 changed lines: cascade ratio 0.00
- tasks ticked: 434 of 435
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 434 (0.000) tagged of 434 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 434 (0.000))

## Tripwires (FR-010) - what fired, or would have

In 1 part(s), 18712 bytes, cut at its rows (462 T555):

- `report/07-tripwires-fr-010-what-fired-or-would-1.md` (18712 bytes)

## Each task, split at its decision points

In 1 part(s), 33025 bytes, cut at its rows (462 T555):

- `report/08-each-task-split-at-its-decision-points-1.md` (33025 bytes, rows T001 to T439)

## Each task's phases (plan D32)

In 10 part(s), 574350 bytes, cut at its rows (462 T555):

- `report/09-each-task-s-phases-plan-d32-1.md` (57882 bytes, rows T001 to T81)
- `report/09-each-task-s-phases-plan-d32-2.md` (61886 bytes, rows T85 to T242)
- `report/09-each-task-s-phases-plan-d32-3.md` (60632 bytes, rows T241 to T203)
- `report/09-each-task-s-phases-plan-d32-4.md` (64114 bytes, rows T216 to T250)
- `report/09-each-task-s-phases-plan-d32-5.md` (62120 bytes, rows T248 to T258)
- `report/09-each-task-s-phases-plan-d32-6.md` (62971 bytes, rows T255 to T275)
- `report/09-each-task-s-phases-plan-d32-7.md` (64820 bytes, rows T282 to T308)
- `report/09-each-task-s-phases-plan-d32-8.md` (63471 bytes, rows T309 to T352)
- `report/09-each-task-s-phases-plan-d32-9.md` (65383 bytes, rows T353 to T400)
- `report/09-each-task-s-phases-plan-d32-10.md` (12907 bytes, rows T378 to T439)

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

In 43 part(s), 2302763 bytes, cut at its rows (462 T555):

- `report/10-each-task-s-decision-log-skeleton-plan-1.md` (65322 bytes, rows T001 to T97)
- `report/10-each-task-s-decision-log-skeleton-plan-2.md` (62358 bytes, rows T99 to T213)
- `report/10-each-task-s-decision-log-skeleton-plan-3.md` (45016 bytes, rows T157 to T241)
- `report/10-each-task-s-decision-log-skeleton-plan-4.md` (65238 bytes, rows T244 to T158)
- `report/10-each-task-s-decision-log-skeleton-plan-5.md` (32911 bytes, rows T158 to T158)
- `report/10-each-task-s-decision-log-skeleton-plan-6.md` (32864 bytes, rows T158 to T158)
- `report/10-each-task-s-decision-log-skeleton-plan-7.md` (40296 bytes, rows T158 to T158)
- `report/10-each-task-s-decision-log-skeleton-plan-8.md` (61281 bytes, rows T203 to T216)
- `report/10-each-task-s-decision-log-skeleton-plan-9.md` (58829 bytes, rows T240 to T243)
- `report/10-each-task-s-decision-log-skeleton-plan-10.md` (56003 bytes, rows T235 to T197)
- `report/10-each-task-s-decision-log-skeleton-plan-11.md` (54056 bytes, rows T228 to T250)
- `report/10-each-task-s-decision-log-skeleton-plan-12.md` (50570 bytes, rows T248 to T253)
- `report/10-each-task-s-decision-log-skeleton-plan-13.md` (48292 bytes, rows T251 to T246)
- `report/10-each-task-s-decision-log-skeleton-plan-14.md` (60808 bytes, rows T249 to T265)
- `report/10-each-task-s-decision-log-skeleton-plan-15.md` (55473 bytes, rows T273 to T258)
- `report/10-each-task-s-decision-log-skeleton-plan-16.md` (54616 bytes, rows T255 to T262)
- `report/10-each-task-s-decision-log-skeleton-plan-17.md` (54616 bytes, rows T266 to T272)
- `report/10-each-task-s-decision-log-skeleton-plan-18.md` (53757 bytes, rows T254 to T264)
- `report/10-each-task-s-decision-log-skeleton-plan-19.md` (59562 bytes, rows T274 to T276)
- `report/10-each-task-s-decision-log-skeleton-plan-20.md` (65145 bytes, rows T278 to T282)
- `report/10-each-task-s-decision-log-skeleton-plan-21.md` (44356 bytes, rows T283 to T284)
- `report/10-each-task-s-decision-log-skeleton-plan-22.md` (44356 bytes, rows T285 to T286)
- `report/10-each-task-s-decision-log-skeleton-plan-23.md` (44356 bytes, rows T287 to T260)
- `report/10-each-task-s-decision-log-skeleton-plan-24.md` (44356 bytes, rows T290 to T291)
- `report/10-each-task-s-decision-log-skeleton-plan-25.md` (44356 bytes, rows T295 to T296)
- `report/10-each-task-s-decision-log-skeleton-plan-26.md` (44356 bytes, rows T297 to T298)
- `report/10-each-task-s-decision-log-skeleton-plan-27.md` (44356 bytes, rows T299 to T300)
- `report/10-each-task-s-decision-log-skeleton-plan-28.md` (58448 bytes, rows T289 to T301)
- `report/10-each-task-s-decision-log-skeleton-plan-29.md` (57609 bytes, rows T303 to T306)
- `report/10-each-task-s-decision-log-skeleton-plan-30.md` (55699 bytes, rows T307 to T311)
- `report/10-each-task-s-decision-log-skeleton-plan-31.md` (64271 bytes, rows T302 to T322)
- `report/10-each-task-s-decision-log-skeleton-plan-32.md` (61774 bytes, rows T323 to T329)
- `report/10-each-task-s-decision-log-skeleton-plan-33.md` (60184 bytes, rows T331 to T336)
- `report/10-each-task-s-decision-log-skeleton-plan-34.md` (60184 bytes, rows T337 to T328)
- `report/10-each-task-s-decision-log-skeleton-plan-35.md` (63284 bytes, rows T345 to T344)
- `report/10-each-task-s-decision-log-skeleton-plan-36.md` (58463 bytes, rows T349 to T356)
- `report/10-each-task-s-decision-log-skeleton-plan-37.md` (63207 bytes, rows T357 to T367)
- `report/10-each-task-s-decision-log-skeleton-plan-38.md` (63207 bytes, rows T368 to T370)
- `report/10-each-task-s-decision-log-skeleton-plan-39.md` (63815 bytes, rows T358 to T391)
- `report/10-each-task-s-decision-log-skeleton-plan-40.md` (58176 bytes, rows T383 to T376)
- `report/10-each-task-s-decision-log-skeleton-plan-41.md` (63960 bytes, rows T381 to T395)
- `report/10-each-task-s-decision-log-skeleton-plan-42.md` (64821 bytes, rows T397 to T430)
- `report/10-each-task-s-decision-log-skeleton-plan-43.md` (4204 bytes, rows T432 to T439)

## What each check cost, per changed line (517261 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| modal-research | 69 | 4 h 00 min | 114195k | 890.9k | 0.000 | 0.2k |
| spec-fidelity | 551 | 29 h 38 min | 93630k | 4760.2k | 0.001 | 0.2k |
| modal-depiction | 85 | 2 h 43 min | 69863k | 594.4k | 0.000 | 0.1k |
| impl-drift | 345 | 7 h 04 min | 60623k | 1961.9k | 0.001 | 0.1k |
| record-format | 264 | 2 h 36 min | 36313k | 840.2k | 0.001 | 0.1k |
| quote-check | 228 | 3 h 19 min | 27754k | 898.2k | 0.000 | 0.1k |
| building-review | 34 | 2 h 39 min | 25631k | 558.9k | 0.000 | 0.0k |
| glyph-check | 33 | 1 h 35 min | 17726k | 339.3k | 0.000 | 0.0k |
| size-audit | 15 | 1 h 20 min | 17469k | 261.4k | 0.000 | 0.0k |
| source-reader | 187 | 2 h 05 min | 15867k | 605.9k | 0.000 | 0.0k |
| source-applicability | 126 | 2 h 27 min | 12692k | 489.0k | 0.000 | 0.0k |
| escalation-check | 62 | 54 min | 6887k | 265.5k | 0.000 | 0.0k |
| modal-form | 64 | 48 min | 4297k | 257.7k | 0.000 | 0.0k |
| work-budget | 17 | 58 min | 3855k | 138.1k | 0.000 | 0.0k |
| translation-check | 88 | 29 min | 3472k | 145.4k | 0.000 | 0.0k |
| spec-fidelity-verify | 4 | 14 min | 1753k | 37.3k | 0.000 | 0.0k |
| intro-check | 3 | 0 min | 58k | 1.6k | 0.000 | 0.0k |
| message-check | 3 | 1 min | 52k | 4.5k | 0.000 | 0.0k |

This report took 272.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
