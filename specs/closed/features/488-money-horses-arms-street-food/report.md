# Feature report - 488-money-horses-arms-street-food

Written by `make feature-report F=488` from 46684 events (2026-12-14T00:35 to 2026-12-22T23:37 UTC), 70 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 488's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 60 h 42 min | 37% |
| other tool | 56 h 13 min | 34% |
| waiting: a background run | 14 h 00 min | 8% |
| tests | 11 h 55 min | 7% |
| idle (over an hour) | 8 h 05 min | - |
| waiting: the GM | 6 h 45 min | 4% |
| waiting: subagent | 4 h 30 min | 3% |
| waiting: source-reader | 2 h 08 min | 1% |
| review | 1 h 51 min | 1% |
| waiting: process-format | 1 h 29 min | 1% |
| waiting: round-arbiter | 1 h 17 min | 1% |
| docs | 48 min | 0% |
| waiting: builder | 33 min | 0% |
| waiting: source-applicability | 31 min | 0% |
| waiting: translation-check | 14 min | 0% |
| waiting: measure-reader | 14 min | 0% |
| edit | 13 min | 0% |
| waiting: close-out-cycle | 12 min | 0% |
| waiting: spec-amend | 12 min | 0% |
| waiting: record-format | 11 min | 0% |
| waiting: process-drift | 9 min | 0% |
| waiting: quote-check | 9 min | 0% |
| waiting: message-check | 8 min | 0% |
| waiting: research-pass | 7 min | 0% |
| waiting: decision-quiz-writer | 6 min | 0% |
| waiting: spec-fidelity | 4 min | 0% |
| waiting: decision-quiz-reader | 4 min | 0% |
| waiting: decision-quiz-grader | 3 min | 0% |
| dispatching: other subagent | 2 min | 0% |
| waiting: spec-cycle | 2 min | 0% |
| writing the spec | 2 min | 0% |
| feature step | 1 min | 0% |
| waiting: intro-check | 1 min | 0% |
| waiting: close-out-runner | 1 min | 0% |
| dispatching: round arbiter | 1 min | 0% |
| dispatching: claims check | 1 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |
| waiting: claims-triage | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: impl-drift | 0 min | 0% |
| waiting: verdict-apply | 0 min | 0% |

The session's own time above; its 6146 subagent tool call(s) (of 22218) are counted apart (0 by the subagent transcripts, 6102 by the hook's `by`, 44 by the agents' windows - an estimate; plan D30). The subagents' own work: 582 run(s), 25 h 56 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 29873 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19996 bytes, rows - to T80)
- `report/02-the-critical-path-and-what-was-spent-2.md` (10175 bytes, rows T565 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 21 h 27 min |
| Bash | 17 h 53 min |
| make lint-fix | 3 h 22 min |
| make wait-reply | 3 h 18 min |
| make crate-checks | 2 h 51 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-applicability | 79 | clean 1, findings 61 |
| spec-fidelity | 76 | BLOCKED 4, CHANGES REQUIRED 1, CLEAR 47, NOT-REVIEWABLE 2, findings 1 |
| source-reader | 67 | clean 5, findings 60 |
| round-arbiter | 52 | CHANGES REQUIRED 1, CLEAR 3, FAITHFUL 1, PASS 2, findings 43 |
| builder | 34 | CLEAR 1, findings 15 |
| process-format | 34 | CLEAR 2, FAIL 1 |
| quote-check | 27 | clean 1, findings 25 |
| record-format | 27 | findings 27 |
| translation-check | 22 | FAITHFUL 22 |
| decision-quiz-reader | 20 | findings 20 |
| decision-quiz-grader | 14 | findings 14 |
| process-drift | 14 | CLEAR 1, FAITHFUL 1, PASS 1, findings 11 |
| spec-cycle | 10 | FAITHFUL 8, findings 2 |
| measure-reader | 9 | findings 8 |
| spec-amend | 9 | BLOCKED 1, CHANGES REQUIRED 1, FAITHFUL 9, findings 14 |
| message-check | 8 | FAIL 4, PASS 5 |
| claims-triage | 7 | - |
| decision-quiz-writer | 7 | findings 7 |
| close-out-cycle | 6 | PASS 6, findings 12 |
| escalation-check | 3 | findings 3 |
| intro-check | 3 | clean 1, findings 2 |
| research-pass | 3 | findings 2 |
| verdict-apply | 2 | - |
| impl-drift | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| process-drift | process-claims | 14 |
| claims-triage | process-triage | 7 |
| source-reader |  | 3 |
| message-check | builder-brief-hooks | 2 |
| message-check | escalation-hooks | 2 |
| message-check | shell-check-hooks | 2 |
| round-arbiter | arbiter-round-spec-fidelity-plan-485-task-procedures-by-kind-t176-3 | 2 |
| round-arbiter | arbiter-round-translation-check-q-0370-3 | 2 |
| round-arbiter | arbiter-round-translation-check-q-0372-3 | 2 |
| source-applicability | sa-hoofcare-japanese-hoof-sandals | 2 |
| source-applicability | sa-hosoi-2002-shogun-horse-buyers | 2 |
| source-applicability | sa-huc-travels-tartary-thibet-vol2 | 2 |
| source-applicability | sa-kanazawa-2022-edo-castle-stable-horses | 2 |
| source-applicability | sa-kawamoto-hagi-horse-breeding | 2 |
| source-applicability | sa-kawato-2020-sengoku-weapons | 2 |
| source-applicability | sa-michie-siberian-overland | 2 |
| source-applicability | sa-mirakudokuraku-2016-kanehira-uma | 2 |
| source-applicability | sa-msystem-2018-nanbu-uma | 2 |
| source-applicability | sa-ndl-crd-umagutsu-saitama | 2 |
| source-applicability | sa-nishitani-2023-chusei-nogyo | 2 |
| source-applicability | sa-note-tenma-uma | 2 |
| source-applicability | sa-rockhill-1891-land-of-the-lamas | 2 |
| source-applicability | sa-shaanxi-tongzhi-36-post-stations | 2 |
| source-applicability | sa-staunton-1797-embassy | 2 |
| source-applicability | sa-timkovski-1827-travels-vol2 | 2 |
| source-applicability | sa-yamamoto-1969-jinba-chinsen | 2 |
| spec-fidelity | plan-485-task-procedures-by-kind-blocks-plan-1257a288 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 4 returned
- reversals (A -> B -> A): 2 - heartbeat.rs 14:52; heartbeat.rs 14:52
- check dispatches 226 over 20831 changed lines: cascade ratio 0.01
- tasks ticked: 10 of 11
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 10 (0.000) tagged of 10 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 10 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 14:52 reversal:/diagram/.worktrees/b3/rust/guard/shared/src/lane_wake/heartbeat.rs
- 14:52 reversal:/diagram/.worktrees/b3/rust/guard/shared/src/lane_wake/heartbeat.rs

## What each check cost, per changed line (20831 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| process-format | 40 | 2 h 46 min | 15431k | 825.8k | 0.002 | 0.7k |
| quote-check | 26 | 52 min | 12266k | 237.0k | 0.001 | 0.6k |
| source-applicability | 62 | 1 h 29 min | 8763k | 295.9k | 0.003 | 0.4k |
| source-reader | 64 | 1 h 06 min | 8593k | 370.6k | 0.003 | 0.4k |
| spec-fidelity | 57 | 1 h 29 min | 7708k | 336.8k | 0.003 | 0.4k |
| spec-fidelity-verify | 13 | 31 min | 6182k | 114.8k | 0.001 | 0.3k |
| record-format | 27 | 21 min | 3841k | 118.2k | 0.001 | 0.2k |
| translation-check | 22 | 10 min | 798k | 47.3k | 0.001 | 0.0k |
| process-drift | 2 | 1 min | 210k | 8.8k | 0.000 | 0.0k |
| message-check | 9 | 1 min | 133k | 6.1k | 0.000 | 0.0k |
| escalation-check | 3 | 1 min | 123k | 3.8k | 0.000 | 0.0k |
| intro-check | 3 | 2 min | 87k | 5.1k | 0.000 | 0.0k |
| impl-drift | 1 | 0 min | 25k | 0.4k | 0.000 | 0.0k |

This report took 113.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
