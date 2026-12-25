# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 14 of 15

Part 14 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)

<!-- item: RN-091 -->
The GM's words: `F503/rulings-2026-12-06.md`, "RN-091: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "And then as for the hook, I think the".

The coordinator was not supremely confident, so it is left here. The record: the pool-idle Stop (rust/guard/session/src/guards/pool_idle_hooks/) blocks the coordinator's turn end whenever a pool tree is free and the scheduling policy has a pick, to be answered by briefing it, a queue line, or a `SCHED_OK:` line. On 2026-12-05 and 2026-12-06 it fired on most of the coordinator's turn ends; its fixes that day narrowed WHAT it names (470 T140 the builder count, T151/T158 how long a SCHED_OK stands, T157 asking the handout's own refusal, T164 the wake offer checking the pick) but not HOW OFTEN it must block: every free slot between the coordinator's turns costs a blocked Stop and a turn. The GM's principle, for every guard: a block is the safety net, not the normal way the work gets done; a guard that blocks on most turns is a failed design whatever its correctness. The candidate the coordinator named, not chosen: the runner hands out ordinary picks itself, as it already does repairs and fix-ups (lane-dispatch=runner), so a free slot fills without a session turn and the Stop fires only when a pick needs a decision. Open questions for the review: whether a headless builder serves an ordinary task as well as the session's dispatched one (its brief's "From the coordinator" notes, the session's view of the work); the memory and count gates; how a builder's report and filings reach the session; and, across every guard, a block-rate budget each guard is held to (make guard-log GUARD= gives the firings).

For the process reviewer, 2026-12-06 - is a large, long-running feature a problem at all? An open question, not a known defect (the GM)

<!-- item: RN-092 -->
The GM's words: `F503/rulings-2026-12-06.md`, "RN-092: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "I think that rather than just presuming that we".

The record at the time (2026-12-06): 468 reached 281 tasks and 470 reached 167 because review findings and follow-ups kept being filed into them (468 T165 carries each tier-review finding into its change's feature), so neither drained to its last tick. Their size was almost all in the done archives (468: tasks-done.md 588K, plan-done.md 643K; live tasks.md 4.6K, plan.md 15.5K), which builders are refused (they read one section by make plan-section). The live files that plan reviews and spec-fidelity read whole were largest in 463 (tasks.md 39K, plan.md 105K) and 449 (31K, 113K). The GM closed 463, 468, 470 and 449 for tidiness (features 476-478 took their open work), not on a measured cost. Questions to measure: what a live plan.md's size costs per plan review and spec-fidelity pass (tokens, by feature, over time); whether any agent or hook reads an archive whole; whether a long-running feature's open count or age predicts cost per landing (feature 456's trial asked a near question and is still filed). The session had proposed a tooling flag for large or growing features; the GM withdrew it pending this review, so no task holds it.

For the process reviewer, 2026-12-06 - does filing a feature justify its time and tokens? (the GM)

<!-- item: RN-093 -->
The GM's words: `F503/rulings-2026-12-06.md`, "RN-093: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Out of curiosity, is it normal for spec reviews".

The case that prompted it: features 476-478 (2026-12-06), each a first spec plus the move of a closing feature's open tasks (463, 449, 468/470) with their plan sections and pointers. Measured from the agents' own durations: 478's spec-cycle ran 9.5 min and 476's 11.0 min to the end of round 1, and each STOPPED there on its drafter's NOT SETTLED list (6 items each) before any spec-fidelity round ran, so a session ruling and a second dispatch followed; 477's was still running. So the first-round time was drafting and moving, not review. Questions to measure: the time and tokens per feature filing across the several hundred filed (the spec-cycle and spec-fidelity ledger rows, make feature-report), split by kind (a container of moved tasks vs. a new design) and by the source feature's size; how often a cycle stops at round 1 on items the session then rules on in one line (476 and 478: 12 items, all ruled in one message each), and whether those could be the drafter's to settle; what each round of spec-fidelity finds that changes the spec. The GM's own bar: a problem if simpler features take this long.

For the process reviewer, 2026-12-06 - small cleanups: one task each, or folded together? (the GM)

<!-- item: RN-094 -->
The GM's words: `F503/rulings-2026-12-06.md`, "RN-094: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "I am also a little curious about the small".

The case: 476's step 11 shakedown (2026-12-06, 16:17Z-23:58Z) filed 33 tasks beside its 71, mostly old-layout leftovers. The smallest units took about 3 minutes of building each and still cost a builder 80-120k tokens (476 T90 80k, T91 103k, T77 118k: the docs every builder reads, the brief, the checks), plus a coordinator turn to brief it. Tasks in one crate gain no parallelism by being separate - the overlap rule runs them one at a time. The session's view: fold small fixes sharing a crate or file group into one task, up to a brief's three-job limit, and keep separate those in different crates (parallel) or needing a decision; `make task-add` could name an open task in the same files to fold a small filing into. Also for the reviewer from the same run: the migration's inventory caught about two thirds of the work - its census scanned code paths, not test worlds and comments.

Follow-up, the same evening (the GM): `make task-add` now TELLS a filer which open task of the same files a small filing could fold into (477 T25, never refused). For the process reviewer: when should folding be done, and when should the tool require it, default to it, or enforce it - the GM finds that worthwhile, not something to build now. The case to measure it on: the 476 shakedown's saved wave (2026-12-06) holds small same-crate filings - T78, T83, T84, T93 in `rust/guard/shared` before R0; T100, T101, T102, T104 in `rust/guard`, and T76, T80 in `rust/guard/shared`, after R0 - left as filed so the reviewer sees them unfolded. On 2026-12-25 the GM ruled that they are held no longer: the 26 left were combined into four standalone tasks, S1511, S1512, S1514 and S1515, and the example is kept as it was filed in commit 7ef9adeab2, `specs/476-step-11-shakedown/tasks.md`.

For the process reviewer, 2026-12-07 - the first step: tooling decisions cited by stable process idents, the way the engine cites research (the GM)

<!-- item: RN-095 -->
The GM's words: `F503/rulings-2026-12-07.md`, "RN-095: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "I think that we're probably going to need some".

The session's proposal beside it (2026-12-07): reuse the research-claims machinery (grammar, units, triage, impl-drift) for process claims; labels MEASURED / RULED / CONVENTION / GUESS / UNMEASURED; each ident carries its re-measure trigger (a date, landings, a figure crossing a line); new code cites, old code sits in a shrinking baseline (docs/settings/gm-attribution-baseline.jsonl's pattern); only choices with a number, a ruling or a real alternative behind them cite. Precedents already in the code: 163 distinct `ask:` ruling ids cited in rust/, `GUARD_EDIT_OK: feature N TN` comments, `GUESS knob` labels, docs/process/process-decisions.md's 34 sections.

Follow-ups, the same night (the GM), two requirements for the process-ident work:

<!-- item: RN-096 -->
The GM's words: `F503/rulings-2026-12-07.md`, "RN-096: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "one of the things that the process reviewer will".

The direct route and base reds (the GM, 2026-12-07), a first case for the process reviewer: 477 T22 reached main by the blocking direct route with an uncovered line; 477 T30 makes the next batch name such a red as main's own and hold the lane on one repair (lane-253: 3 changes held 24.4 min, once in about 8 hours); 477 T31 (land a batch past a red main already carries) is held for this; a full-lane coverage run took 373.6 s in lane-253.

<!-- item: RN-097 -->
The GM's words: `F503/rulings-2026-12-07.md`, "RN-097: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "this is a good thing to hand off to".

Checklists and adversarial briefs, per process decision? (the GM, 2026-12-07):
