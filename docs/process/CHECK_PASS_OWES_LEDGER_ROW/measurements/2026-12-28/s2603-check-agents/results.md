# Which check agents need to exist (S2603, the GM 2026-12-28 1:05 PM ET: "I am also curious which of these actually need to exist")

**Method.** 2026-12-28. `.claude/agents` holds 51 files (the task's title says 48); all 51 are listed. Runs, price and last run:
`python3 -I runs.py` from the clone's root (beside this file), over every transcript Claude Code keeps, subagents and headless sessions
by agent type. They go back to 2026-12-17 only, so "14 days" is 11 to 12 days here. Price is M of price: a fresh token of
claude-opus-5-5 weighs 1, the other kinds by list price. Found/acted: `make review-yield` (the ledger since 2026-09-26), findings
acted on of passes. Other verdicts: `make note-marks`, `make restart-reviews`, the `rulings/` files, `builder-steps.json`.
What is not measured: whether an acted-on finding was right, and runs or prices before 2026-12-17. A check against
`make agent-census`: spec-fidelity's subagent runs 2,470 here, 2,466 there a few minutes earlier.

Endings: **keep**; **needed** (ask of it only when needed, which what starts it already does); **script** (make a script);
**GM told** (kept, and his own words made it). No agent is joined: the near pairs differ in model, in what they may write, or in what they are blind to.

| agent | asked for by | runs | price M | last run | what it changed | a script? | ending |
|---|---|---|---|---|---|---|---|
| builder | the brief; no check | 3411 | 2564.0 | 12-28 | builds | no | keep |
| measure-reader | the session; no check | 148 | 52.3 | 12-28 | figures | no | keep |
| close-out-runner | the close-out workflow | 2802 | 37.5 | 12-25 | judges nothing | wholly | script |
| spec-fidelity | rule: plan and spec review (GM) | 2526 | 284.1 | 12-28 | 2009 acted / 6189 passes | no | keep |
| spec-fidelity-verify | round routing | 113 | 19.0 | 12-28 | 228 / 460 | no | keep |
| spec-amend | spec-cycle | 71 | 33.0 | 12-28 | writes the amendment | no | keep |
| spec-cycle | the session (GM: less chatter) | 67 | 17.5 | 12-28 | runs a loop | its loop | script |
| tier-cycle | the runner, past review-tier=builder | 0 | 0 | none kept | nothing owed now | its loop | needed |
| escalation-check | rule: before the GM is told | 57 | 5.0 | 12-28 | 366 / 378 | no | keep |
| round-arbiter | tripwire or round cap (GM) | 419 | 45.3 | 12-28 | rulings in all files: 84 continue, 67 accept, 3 process-fault | first part, not shown | keep; measure |
| restart-review | 3 stopped builders (GM) | 36 | 5.0 | 12-27 | 17 continue, 2 stop, 1 split, 16 no verdict | no | keep |
| builder-step-check | a new builder step | 62 | 11.9 | 12-28 | rows now: 45 adopt, 7 refuse | no | needed |
| coverage-check | `make coverage-bundle` (GM) | 25 | 7.6 | 12-28 | last replies held CAPTURED 99 times, PARTIAL 89; now 59 of 65 marks CAPTURED, 6 not judged | no | needed; rename |
| session-desk | the watchdog | 272 | 56.7 | 12-28 | does the asks | no | keep |
| desk-read | the watchdog | 2 | 0.3 | 12-28 | too few to say | no | keep |
| pace-look | the runner, each 4 hours | 19 | 13.0 | 12-28 | files tasks; not counted | `make pace` is the first part already | keep |
| complaint-count | a GM complaint | 19 | 2.8 | 12-28 | 5 complaints open | no | needed |
| complaint-read | a GM complaint | 2 | 0.4 | 12-28 | 2 of 2 numbers sent back | no | needed |
| question-miss | the GM's corrections, daily | 3 | 0.9 | 12-28 | 32 rows: 9 named, 5 task, 13 open | no | keep |
| message-check | a changed guard message (GM) | 223 | 3.9 | 12-28 | 232 / 498 | budget already is | needed |
| process-format | a changed process ident (GM) | 609 | 42.0 | 12-25 | 622 / 649 | its checked rules already are | needed |
| verdict-apply | close-out | 496 | 21.2 | 12-25 | applies verdicts | no | needed |
| fix-reader | close-out | 216 | 21.7 | 12-25 | completes set-asides | no | needed |
| process-drift | `make claims-owed KIND=process` (GM) | 215 | 16.6 | 12-25 | 211 / 216 | no | needed |
| process-measurer | a self-assessment run (GM) | 1 | 0.3 | 12-25 | one run on record | first part (runs commands) | needed |
| process-assessor | a self-assessment run (GM) | 1 | 0.2 | 12-25 | one run on record | no | needed |
| decision-quiz-writer | `make decision-quiz` (GM) | 0 | 0 | none kept | 10 idents have quiz bundles | no | needed |
| decision-quiz-reader | the same | 0 | 0 | none kept | the same | no | needed |
| decision-quiz-grader | the same | 0 | 0 | none kept | the same | no, answers are prose | needed |
| claims-triage | `make claims-triage` | 169 | 3.5 | 12-26 | clears claims before impl-drift | no | keep |
| impl-drift | `make claims-owed` (GM) | 22 | 1.6 | 12-26 | 1049 / 1387 | no | keep |
| modal-triage | `make modal-triage` | 2 | 0.03 | 12-24 | clears pop-ups | no | needed |
| modal-research | `make record-owed` (GM) | 4 | 0.7 | 12-25 | 205 / 246 | no | needed |
| modal-depiction | `make record-owed` (GM) | 1 | 0.1 | 12-25 | 289 / 476 | no | needed |
| modal-form | `make record-owed` (GM) | 6 | 0.2 | 12-25 | 202 / 236 | no | needed |
| research-pass | a research question | 87 | 76.7 | 12-25 | no ledger rows; its passes are the record's sources | no | keep |
| source-reader | `make record-owed` (GM) | 1489 | 174.6 | 12-26 | 2844 / 3036 | no | keep |
| source-applicability | `make record-owed` (GM) | 534 | 83.7 | 12-26 | 1326 / 1408 | no | keep |
| quote-check | `make record-owed` | 621 | 130.8 | 12-25 | 1282 / 1421 | VERBATIM already is | keep |
| record-format | `make record-owed` (GM) | 592 | 52.4 | 12-25 | 1384 / 1494 | prepass already is | keep |
| intro-check | `make record-owed` (GM) | 87 | 2.8 | 12-25 | 130 / 196 | no | keep |
| translation-check | `make translation-owed` (GM) | 520 | 35.8 | 12-25 | 468 / 939 | no | keep |
| record-style | feature 292, closed (GM) | 0 | 0 | ledger 10-01 | 1 measured ledger row | no | keep; GM told |
| source-filter | `make uncited` (GM) | 0 | 0 | none kept | the filter of feature 312: 1085 kept, 1767 not | no | needed |
| size-exception | a page over the cap (GM) | 0 | 0 | none kept | no page has a limit of its own | no | needed |
| size-audit | a new sized kind (GM) | 0 | 0 | ledger 11-22 | 14 / 32 | band check after it already is | needed |
| building-review | a new or revised sheet (GM) | 0 | 0 | ledger 11-23 | 70 / 104 | no | needed |
| settlement-review | a new map, form or tier (GM) | 0 | 0 | ledger 11-03 | 3 / 9 | no | needed |
| glyph-check | a new or redrawn element (GM) | 0 | 0 | ledger 12-01 | 68 / 243, 80 dismissed | no | needed |
| fix-check | a `gm-fix` declared | 0 | 0 | ledger 10-02 | 2 / 5 | no | needed |
| work-budget | a rebuilt hamlet stage (GM) | 0 | 0 | ledger 11-22 | 230 / 238 | no | needed |

**Filed.** S2611 (rename), S2615 (close-out-runner), S2616 (spec-cycle), S2613 (measure the arbiter's first part).

**Restart reviews with no verdict.** 15 of the 16 are one burst, 2026-12-27 02:40Z to 05:00Z; none since. Not filed.

**For the GM.** `record-style` is kept, and he is told, not asked (escalation-check, 2026-12-28). Its finds are over the bars of
`PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds` (its one measured run: 1 FAIL, 2 NOTE), and it is idle only while research is off.
He is told with his own words beside it, since it was made for feature 292, which is closed
(`specs/closed/features/292-research-presentation-style/request.md`): "I do have some new style rules, which should probably become
subagent checks or something." `research/STYLE.md` names it.
