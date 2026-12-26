# M11 - what the spec-kit task route adds over a direct tweak (measured 2026-11-26, read-only) - part 2 of 2

Part 2 of [m11-results.md](../m11-results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Table 2 - timeline (m11-timeline.py; the "filed" column is NOT MEASURED - only three tasks have a filing commit of their own, ignore it and its median)

| task | filed | builder start | first code edit | builder end | code commit | tick (landed) | filed->landed min | builder start->landed | first code edit->code commit | task-time: whole min / blocking |
|---|---|---|---|---|---|---|---|---|---|---|
| T252 | 25 23:20 | 25 23:33 | 25 23:37 | 25 23:42 | 25 23:43 | 25 23:43 | 24 | 11 | 6 | 15 / 11 |
| T263 | 26 04:20 | 26 04:23 | 26 04:29 | 26 05:06 | 26 05:48 | 26 05:51 | 91 | 88 | 79 | 61 / 20 |
| T267 | 26 07:51 | 26 07:06 | 26 07:08 | 26 07:49 | 26 07:50 | 26 07:53 | 2 | 47 | 42 | 52 / 3 |
| T268 | - | 26 12:39 | 26 12:40 | 26 13:19 | 26 13:21 | 26 13:27 | - | 48 | 40 | 107 / 53 |
| T269 | - | 26 13:37 | 26 13:40 | 26 14:26 | 26 14:31 | 26 14:33 | - | 56 | 51 | 78 / 38 |
| T270 | - | 26 13:37 | 26 13:39 | 26 14:21 | 26 14:28 | 26 14:27 | - | 50 | 49 | 55 / 5 |
| T271 | - | 26 13:37 | 26 13:42 | 26 14:19 | 26 14:20 | 26 14:25 | - | 48 | 38 | 56 / 6 |
| T272 | - | 26 12:39 | 26 12:44 | 26 13:21 | 26 13:15 | 26 13:20 | - | 40 | 32 | 87 / 12 |
| T248 | 25 20:43 | 25 22:44 | 25 22:53 | 25 23:24 | 25 23:25 | 25 23:31 | 168 | 47 | 32 | 57 / 39 |
| T249 | 25 23:20 | 25 22:44 | 25 22:49 | 25 23:15 | 25 23:16 | 25 23:19 | -1 | 35 | 27 | 61 / 35 |
| T262 | 26 03:42 | 26 03:43 | 26 03:49 | 26 04:12 | 26 04:16 | 26 04:22 | 39 | 38 | 27 | 139 / 70 |
| median, the 8 small | | | | | | | 24 (n=3) | 48 | 41 (n=8) | 59 / 12 |

## Table 3 - make task-time categories, the 8 small tasks (m11-tt-small.py)

| group (make task-time categories) | median machine min | share of the 8 tasks' machine min | median blocking min | share of blocking | per task: T252 T263 T267 T268 T269 T270 T271 T272 |
|---|---|---|---|---|---|
| f+g compile, tests, hook suites, gate | 38.5 | 50% | 1.0 | 9% | 1 27 41 38 40 40 39 31 |
| b/c builder model turns (code, plan text, commands) | 7.3 | 15% | 0.0 | 8% | 8 15 5 7 26 5 8 5 |
| waits | 0.0 | 10% | 0.8 | 31% | 0 0 0 50 0 0 0 1 |
| other: shell reads and file edits | 0.8 | 10% | 0.0 | 7% | 1 5 0 0 0 2 0 42 |
| d plan review (agents + commands) | 3.5 | 6% | 0.0 | 2% | 1 9 3 4 4 3 4 3 |
| h main session turns | 1.5 | 3% | 1.5 | 10% | 1 1 1 4 3 2 1 2 |
| g landing, git | 1.6 | 3% | 0.9 | 5% | 1 1 1 2 2 2 3 2 |
| a spec-kit step (task-add, task-start, decide) | 0.2 | 1% | 0.2 | 2% | 0 1 0 1 0 0 0 0 |
| other: Makefile targets the guard's table does not book | 0.0 | 0% | 0.0 | 1% | 1 0 0 0 1 0 0 0 |
| other: record builds and docs | 0.0 | 0% | 0.0 | 1% | 0 0 0 0 2 0 0 0 |
| other: map generation | 0.2 | 0% | 0.1 | 0% | 0 0 0 0 0 0 0 0 |
| e claims round | 0.1 | 0% | 0.0 | 0% | 0 0 0 0 0 0 0 0 |
| other: python3 | 0.1 | 0% | 0.0 | 0% | 0 0 0 0 0 0 0 0 |
| other: review: other commands | 0.0 | 0% | 0.0 | 0% | 0 0 0 0 0 0 0 0 |
| the GM | 0.0 | 0% | 0.0 | 21% | 0 0 0 0 0 0 0 0 |
| other: the GM's filter: agents (escalation-check) | 0.0 | 0% | 0.0 | 1% | 0 0 0 0 0 0 0 0 |
| all | 58.7 | 100% | 11.9 | 100% | 15 61 52 107 78 55 56 87 |

## Table 4 - taskless commits on main since 2026-11-19 (m11-direct.py; the glossary .json rows are page-session data, not tweaks)

commits since 2026-11-19: 1608 naming no task: 772 of those touching tooling/engine code files: 27
no-task commits by what they touch: [('record', 630), ('spec', 46), ('research+spec', 17), ('record+spec', 13), ('tooling', 11), ('record+research+spec', 10), ('research', 10), ('engine+record+research+spec', 5), ('doc', 5), ('doc+record+spec', 4), ('doc+spec', 3), ('engine+research+spec', 3)]
code-touching no-task commits: files median 2 max 24 lines median 31 max 320
a459fb6bbe 2026-11-26T02:07 {'record': 3, 'doc': 1, 'tooling': 1, 'spec': 3} lines 2 | process decision: two code builders at once in reused worktrees, three or four only for work that compiles nothing (the GM's pre-approval of 2026-11-2 | ['scripts/container/builder-brief.md']
10324503cc 2026-11-26T02:02 {'record': 1, 'engine': 5, 'research': 18, 'spec': 2} lines 64 | 451 page session P17, on the GM's question of 2026-11-26: 0156 records which side of the wall the debased households' quarters stood on (China both -  | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/29300-debased household.json', 'l7r/diagram/interactive/assets/glossary/29310-musician household.json', 'l7r/diagram/interactive/assets/glossary/29320-beggar household.json', 'l7r/diagram/interactive/assets/glossary/29330-music office.json']
6acb69f1e1 2026-11-26T00:48 {'record': 2, 'engine': 4, 'research': 14, 'spec': 3} lines 45 | 451 page session P16 and the GM's answer of 2026-11-26: 0173 counts the samurai country estates in a provincial city's 3,000 (his ruling of 2026-11-24 | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/29270-stewardship province.json', 'l7r/diagram/interactive/assets/glossary/29280-dynasty province.json', 'l7r/diagram/interactive/assets/glossary/29290-Unicorn Clan.json']
a5256e0dd5 2026-11-25T22:40 {'doc': 3, 'record': 3, 'tooling': 1} lines 15 | two process decisions closed on the GM's pre-approval (2026-11-25): a feature's first task may be built while its PLAN review runs once the spec is FA | ['scripts/container/builder-brief.md']
97d61e7343 2026-11-24T20:32 {'record': 3, 'engine': 1, 'research': 5, 'spec': 1} lines 2 | 454: C2 - quote-check reads the hand-moved words on 0344 and 0345; page labels, two Gao lines, the corrected checks report | ['l7r/diagram/interactive/assets/glossary/28960-coolie.json']
f9c4f52e53 2026-11-24T20:14 {'engine': 1} lines 82 | 454: the assembled glossary | ['l7r/diagram/interactive/assets/glossary.json']
866f28a072 2026-11-24T20:13 {'engine': 12, 'research': 17, 'spec': 1} lines 94 | 454: C2 round 1 - intro, quote, format, translation and applicability findings applied to 0344, 0345 and five write-ups; Morse p. 24 read on its image | ['l7r/diagram/interactive/assets/glossary/28910-chop.json', 'l7r/diagram/interactive/assets/glossary/28920-tea-factor.json', 'l7r/diagram/interactive/assets/glossary/28930-supercargo.json', 'l7r/diagram/interactive/assets/glossary/28940-Songluo.json', 'l7r/diagram/interactive/assets/glossary/28950-godown.json']
e0db6b1276 2026-11-24T18:05 {'tooling': 1} lines 6 | the footnote hold's test: its asserts on single lines, every line reached | ['rust/guard/shared/src/checks/handle/tests.rs']
bac0a34693 2026-11-24T18:01 {'tooling': 1} lines 20 | the footnote hold's fix written with no branch a test cannot reach | ['rust/guard/shared/src/checks/handle.rs']
e234fa56b3 2026-11-24T17:57 {'tooling': 1} lines 17 | the footnote hold's test formatted (rustfmt) | ['rust/guard/shared/src/checks/handle/tests.rs']
b598204378 2026-11-24T17:43 {'tooling': 2} lines 56 | checks: a refused dispatch keeps the footnote hold's trip (ruling ask:454-c1b-fixloop-retrip) | ['rust/guard/shared/src/checks/handle.rs', 'rust/guard/shared/src/checks/handle/tests.rs']
6152e19430 2026-11-24T17:24 {'engine': 5, 'research': 15, 'spec': 1} lines 58 | 454: C1b round one - the checks' edits applied on 0339, 0340, 0341 and 0343: the 1823 safflower loss is a little under 16 percent (24 is Iwata's trial | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/28860-four-blow.json', 'l7r/diagram/interactive/assets/glossary/28870-Michinoshima.json', 'l7r/diagram/interactive/assets/glossary/28880-Ryukyu-kan.json', 'l7r/diagram/interactive/assets/glossary/28890-domain notes.json']
b962680be5 2026-11-24T16:46 {'engine': 3, 'research': 16, 'spec': 2} lines 27 | 454: S1b - the corrections the checks left open: the Harima iron dated as an undated six-blow reckoning in a book of the Genbun years and its silver g | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/16670-shiso.json', 'l7r/diagram/interactive/assets/glossary/28850-Shiso district.json']
d63186cb79 2026-11-24T16:20 {'record': 3, 'engine': 5, 'research': 5, 'spec': 1} lines 32 | 454: C1 - the glossary's Sparrow term narrowed to the clan (it would have caught 0258's sparrow boards), wari and shiso widened to their other senses, | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/16670-shiso.json', 'l7r/diagram/interactive/assets/glossary/28630-Sparrow Clan.json', 'l7r/diagram/interactive/assets/glossary/28630-Sparrow.json', 'l7r/diagram/interactive/assets/glossary/28830-wari.json']
6ca7fde745 2026-11-24T15:49 {'engine': 24, 'other': 1, 'research': 33, 'spec': 1} lines 320 | 454: C1 round one - the checks' edits applied on 0339-0342 and 25 registry write-ups (intro-check, record-format, quote-check, translation-check, sour | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/28630-Sparrow.json', 'l7r/diagram/interactive/assets/glossary/28640-bar iron.json', 'l7r/diagram/interactive/assets/glossary/28650-Joshu.json', 'l7r/diagram/interactive/assets/glossary/28660-fixed courier house.json']
c3d8d57a36 2026-11-24T12:39 {'tooling': 1} lines 3 | apply-edits fix: the test's doc comment passes the doc lint | ['rust/guard/shared/src/checks/reply.rs']
926e10e593 2026-11-24T12:32 {'tooling': 1} lines 23 | apply-edits: the checks' contract line "EDIT: none - <why>" is no unread EDIT | ['rust/guard/shared/src/checks/reply.rs']
c55b2f649f 2026-11-24T12:13 {'record': 1, 'engine': 3, 'research': 14, 'spec': 3} lines 50 | 453: round 2 of the record checks - the hand fixes the checks asked for (the jail's bran and empty bales, pay by the man, the quoted headings), their  | ['l7r/diagram/interactive/assets/glossary.json', 'l7r/diagram/interactive/assets/glossary/20180-by-employment.json', 'l7r/diagram/interactive/assets/glossary/28590-Kwantung territory.json']
3f724f31c6 2026-11-24T11:58 {'engine': 4, 'research': 24} lines 31 | 453: round 1 of the record checks on 0335-0337 and their nineteen sources - the checks' own edits applied and recorded | ['l7r/diagram/interactive/assets/glossary/28550-guan.json', 'l7r/diagram/interactive/assets/glossary/28560-Karafuto.json', 'l7r/diagram/interactive/assets/glossary/28570-South Seas Agency.json', 'l7r/diagram/interactive/assets/glossary/28580-settlement price.json']
f7c105b4a0 2026-11-24T11:50 {'tooling': 8, 'record': 1} lines 149 | Tooling from diagram-backlog, landed alone mid-feature (make land-tooling, feature 379) | ['.claude/agents/building-review.md', '.claude/agents/impl-drift.md', '.claude/agents/intro-check.md', '.claude/agents/modal-depiction.md', '.claude/agents/quote-check.md']
a872b46eff 2026-11-24T07:32 {'tooling': 1} lines 1 | ignore *.profraw: coverage byproducts a test run leaves in the clone root, which blocked sync-with-main as uncommitted changes (2026-11-24) | ['.gitignore']
bce1e28014 2026-11-22T17:38 {'tooling': 9} lines 233 | 449 arbiter fix: the reversal tripwire holds only its own session | ['rust/guard/shared/src/checks/arbiter.rs', 'rust/guard/shared/src/checks/arbiter/tests.rs', 'rust/guard/shared/src/checks/handle.rs', 'rust/guard/shared/src/checks/rounds.rs', 'rust/guard/shared/src/checks/rounds/tests.rs']
38c3a1c8fa 2026-11-22T09:53 {'tooling': 2} lines 57 | 449: the plan archive keeps a bundle's block while any task it lists is open | ['rust/gate/crates/plan/src/plan/task.rs', 'rust/gate/crates/plan/src/plan/task/tests.rs']
6570db3de4 2026-11-22T09:35 {'doc': 1, 'tooling': 3} lines 95 | 449 arbiter fix: a review dispatch is refused while its paired gate reads red, PAIR_OK or not | ['rust/guard/src/guards/pair_hooks/review.rs', 'rust/guard/src/guards/pair_hooks/tests.rs', 'tests/hooks/test-pair-hooks.sh']
ee2f44fbc5 2026-11-22T09:05 {'tooling': 1} lines 9 | run-plausible's history test holds an incremental gate only to the floor the check itself holds it to | ['rust/gate/crates/checks/src/checks/run_plausible/tests.rs']
4ceb12ad0f 2026-11-22T08:53 {'tooling': 2} lines 10 | land-alone: the clone's review verdicts seeded into the landing worktree, as its kept check results are | ['rust/gate/crates/land/src/land/alone/tests.rs', 'scripts/land-alone.sh']
46af955365 2026-11-22T08:29 {'record': 2, 'tooling': 1} lines 6 | 449: the 20 owed claims checked IN-STEP by impl-drift (claims-owed names none); the bundle test's formatting | ['rust/gate/crates/plan/src/plan/lint/tests.rs']

## Table 5 - the taskless tooling changes, minutes (m11-direct-min.py)

| direct change | commits | code files | code lines | first edit -> last commit, min | follow-up commits (format, lint, coverage) | make targets its session ran in the span (count, summed min) |
|---|---|---|---|---|---|---|
| footnote hold keeps its trip (arbiter ruling ask:454-c1b-fixloop-retrip) | 4 | 2 | 99 | 5 | 3 | rust-format 2/0.0, rust-test 1/0.5, rust-cover 1/1.1, static 1/0.0, land 1/0.0 |
| apply-edits: "EDIT: none" is no unread EDIT | 2 | 1 | 26 | 8 | 1 | land 2/0.0, rust-lint 2/0.6, plan-verdict 1/0.1, rust-test 1/0.6, land-tooling 1/0.0, quick 1/0.0, static 1/0.0 |
| land-tooling: 8 agent/tooling files | 1 | 8 | 149 | no Edit event found (edited by a shell command, or another log) | 0 | |
| .gitignore *.profraw | 1 | 1 | 1 | no Edit event found (edited by a shell command, or another log) | 0 | |
| 449 arbiter fix: reversal tripwire holds its own session | 1 | 9 | 233 | no Edit event found (edited by a shell command, or another log) | 0 | |
| 449: plan archive keeps a bundle block | 1 | 2 | 57 | no Edit event found (edited by a shell command, or another log) | 0 | |
| 449 arbiter fix: review dispatch refused while gate red | 1 | 4 | 97 | 4 | 0 | rust-test 3/0.8, rust-cover 3/0.3, rust-lint 1/0.1, format 1/0.0, rust-format 1/0.4, hooks-test 1/0.0, arbiter-fix-done 1/0.0 |
| run-plausible history test floor | 1 | 1 | 9 | no Edit event found (edited by a shell command, or another log) | 0 | |
| land-alone seeds review verdicts | 1 | 2 | 10 | 181 | 0 | rust-test 41/22.3, decide 29/1.4, plan-verdict 23/0.3, format 21/1.5, map 21/1.1, claims-bundle 20/1.3, claims-owed 19/0.5, closing-checks 18/0.0 |
| bundle test formatting (with a claims record) | 1 | 1 | 6 | 7 | 0 | rust-test 6/1.5, plan-delta 2/0.1, plan-verdict 2/0.0, verify 2/0.1, arbiter-fix-done 1/0.0, claims-triage 1/0.0, claims-owed 1/0.0, claims-bundle 1/0.0 |

median first edit -> last commit: 7 min over 5 changes with Edit events (range 4-181)

## The coordinator make land runs, each task own (from the main transcript): T252 0.8; T263 2.8; T267 2.9; T268 6.0; T269 1.9; T270 1.8 + 2.1 (the code, left out); T271 4.8; T272 3.3 + 1.3 (owed ledger row). The runs column of the coordinator table above also lists neighbors named in the same command.
