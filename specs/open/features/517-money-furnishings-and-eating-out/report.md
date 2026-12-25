# Feature report - 517-money-furnishings-and-eating-out

Written by `make feature-report F=517` from 10010 events (2026-12-23T17:17 to 2026-12-25T02:06 UTC), 73 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 5 h 17 min | 44% |
| thinking | 2 h 44 min | 23% |
| waiting: source-reader | 1 h 06 min | 9% |
| docs | 1 h 00 min | 8% |
| review | 41 min | 6% |
| waiting: round-arbiter | 24 min | 3% |
| waiting: source-applicability | 21 min | 3% |
| waiting: quote-check | 16 min | 2% |
| waiting: record-format | 8 min | 1% |
| waiting: translation-check | 3 min | 0% |
| feature step | 3 min | 0% |
| dispatching: record check | 1 min | 0% |
| writing the spec | 1 min | 0% |
| waiting: intro-check | 1 min | 0% |
| edit | 0 min | 0% |
| waiting: a background run | 0 min | 0% |

The session's own time above; its 3590 subagent tool call(s) (of 4856) are counted apart (0 by the subagent transcripts, 3590 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 197 run(s), 4 h 57 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 841 | 206 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 61 | 45 | 1 | 281 | 0 | 0 | 0 | 98 | 0 | 24 | 0 | 0 | 0 | 0 | 0 | 124 |
| S1 | 37 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 8 | 0 | 11 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 16 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 2 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T06 | 47 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 41 |
| T01 | 10 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 25 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 24 |
| T08 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 |
| all | 991 | 224 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 69 | 55 | 5 | 294 | 0 | 0 | 0 | 118 | 0 | 24 | 0 | 0 | 0 | 0 | 0 | 202 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 195 | 292 | 58894.0 | 1493.1 | 0.0 | 0.0 | 0 | 0 | source-reader 92, source-applicability 29, translation-check 22, quote-check 20, record-format 20, round-arbiter 8, intro-check 4 |
| T06 | 2 | 5 | 1491.3 | 35.4 | 0.0 | 0.0 | 0 | 0 | quote-check 1, source-reader 1 |
| all | 197 | 297 | 60385.2 | 1528.5 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 991 min of wall clock; beside it, the agents' own minutes summed: 297 min over 197 agents, 60385.2k tokens in and 1528.5k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 841 min, carried 147 min, named 3 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 1 min, an agent 0 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 804 | 737.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 113.8 | 74.4 | 0.2 | 548.7 | 332.7 |
| T06 | 1 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.0 |
| T01 | 1 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.0 | 0.0 |
| T03 | 1 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 0.0 |
| T08 | 1 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 0.9 |
| T04 | 1 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 | 0.0 |
| all | 809 | 741.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 113.8 | 74.4 | 4.5 | 548.7 | 333.7 |

runs: 809 Bash calls of every session and agent (45 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 22 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 4 h 31 min |
| make apply-edits | 38 min |
| make reserve | 6 min |
| make archive-find | 4 min |
| Read | 2 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 133 | clean 2, findings 91 |
| source-applicability | 29 | findings 29 |
| translation-check | 24 | FAITHFUL 22 |
| quote-check | 22 | clean 1, findings 20 |
| record-format | 22 | findings 20 |
| round-arbiter | 8 | findings 7 |
| intro-check | 4 | findings 4 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-reader | 517c-r1-k-bassino-2006-gpih-mitsui-sr | 3 |
| source-reader | 517c-r1-k-boj-imes-edo-ichiryo-sr | 3 |
| source-reader | 517c-r1-k-cooper-1871-pioneer-sr | 3 |
| source-reader | 517c-r1-k-dongjing-menghualu-juan4-sr | 3 |
| source-reader | 517c-r1-k-jin-ping-mei-cihua-sr | 3 |
| quote-check | 517c-r1-q0538-qc | 2 |
| record-format | 517c-r1-q0537-rf | 2 |
| record-format | 517c-r1-q0538-rf | 2 |
| source-reader | 517a-0517 | 2 |
| source-reader | 517a-0517-s1b-1 | 2 |
| source-reader | 517a-0517-s1b-2 | 2 |
| source-reader | 517a-0518 | 2 |
| source-reader | 517b-bassino-2006-gpih-mitsui | 2 |
| source-reader | 517b-gao-shouxian-jiuqing-wuliao | 2 |
| source-reader | 517b-kendall-1913-wayfarer | 2 |
| source-reader | 517b-kibi-gunsho-2-sakushuki | 2 |
| source-reader | 517b-morisada-manko-6-ndl | 2 |
| source-reader | 517b-oakura-1840-travel-diary | 2 |
| source-reader | 517b-oishi-1966-tenpo13-bukka-kakiage | 2 |
| source-reader | 517b-shen-bang-wanshu-zaji | 2 |
| source-reader | 517b-shoshiki-shirabe-16-ndl-2548856 | 2 |
| source-reader | 517b-standing-1842 | 2 |
| source-reader | 517b-standing-other | 2 |
| source-reader | 517b-tamonin-nikki-1 | 2 |
| source-reader | 517b-tanigama-2009-waraji | 2 |
| source-reader | 517b-xiong-2015-qimen-household | 2 |
| source-reader | 517b-yamagata-keizai-shiryo-ndl-969719 | 2 |
| source-reader | 517b-yamanaka-kobori-1988-nakai-funerals | 2 |
| source-reader | 517c-r1-k-buko-nenpyo-2-ndl-2605164-sr | 2 |
| source-reader | 517c-r1-k-dongjing-menghualu-juan2-sr | 2 |
| source-reader | 517c-r1-k-edo-jidai-samazama-ndl-1187205-sr | 2 |
| source-reader | 517c-r1-k-gray-1875-walks-canton-sr | 2 |
| source-reader | 517c-r1-k-harimazecho-ndl-2586692-sr | 2 |
| source-reader | 517c-r1-k-iwahashi-2010-zenmonme-tsugaru-sr | 2 |
| source-reader | 517c-r1-k-kinri-goyo-nikki-2592915-sr | 2 |
| source-reader | 517c-r1-k-morisada-litters-ndl-sr | 2 |
| source-reader | 517c-r1-k-nagoya-shishi-seiji-2-ndl-sr | 2 |
| source-reader | 517c-r1-k-osaka-shishi-1-sr | 2 |
| source-reader | 517c-r1-k-uchiura-gyomin-shiryo-1884975-sr | 2 |
| source-reader | 517c-r2-k-allen-sr | 2 |
| source-reader | 517c-r2-k-gao-sr | 2 |
| source-reader | 517c-r2-k-liu-sr | 2 |
| translation-check | 517c-r1-q0537-tr | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 234 over 91596 changed lines: cascade ratio 0.00
- tasks ticked: 8 of 9
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 8 (0.000) tagged of 8 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 8 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (91596 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 21 | 39 min | 15886k | 241.9k | 0.000 | 0.2k |
| source-reader | 93 | 1 h 34 min | 13382k | 537.6k | 0.001 | 0.1k |
| source-applicability | 29 | 54 min | 9626k | 270.2k | 0.000 | 0.1k |
| record-format | 20 | 15 min | 3537k | 101.1k | 0.000 | 0.0k |
| translation-check | 22 | 9 min | 1502k | 59.3k | 0.000 | 0.0k |
| intro-check | 4 | 1 min | 209k | 3.5k | 0.000 | 0.0k |

This report took 52.3 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
