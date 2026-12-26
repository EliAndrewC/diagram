---
kind: adopted
title: the citation trials - each converted decision's rule sites listed and cited by the conversion procedure's citation step, one trial at a time, before the rollout to the other decisions
for: a rule's every enforcing and instructing site names its ident, so its refs.json lists its readers; the GM's gate (2026-12-13) holds the rollout until he reviews the trials' minutes, tokens, missed sites, duplicates and procedure changes
measured: 2026-12-15
first-audit: after three successful trials in a row or the tenth trial, whichever is first (the GM, 2026-12-19), the figures files side by side - minutes and tokens per trial, sites missed (found later by a check or review), and whether each trial's procedure changes cut the next one's close-out
measurement: docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/GATE_PREFLIGHT_FIRST.md - trial 1 (485 T24): 25.6 min builder, about 33 min and about 649k tokens close-out, 8 sites and 13 citation lines (refs.json 1 -> 18), 0 duplicates, 3 procedure changes made and 5 filed; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/NO_POLLING.md - trial 2 (485 T33): 16 min builder, about 30 min and about 500k tokens close-out, 26 sites (refs.json 3 -> 33), 1 duplicate, format runs 15-8-6; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/COORDINATOR_KEPT_AWAKE.md - trial 3 (485 T39): 18 min builder, about 40 min checks plus about 26 min re-conversion of a stale decision, 33 sites, drift 48/49, format runs 33-32-20; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/COORDINATOR_ONLY_ORCHESTRATES.md - trial 4 (485 T47): 29 min builder after a 35 min pre-citation format pass, about 60 min close-out from the main session (~25 turns), 25 sites, drift 54/58 with 2 real guard defects (477 T561, T562), format runs 11-16-9; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/PLAN_REVIEWED_BEFORE_TICK.md - trial 5 (485 T57): about 35 min builder (1,302k tokens), about 40 min and about 538k tokens close-out in one close-out-cycle dispatch (3 main-session turns with two resumes), 31 sites plus 3 pointer sites (refs.json 9 -> 54), 0 duplicates, format accepted on its 4th run (ask:PLAN_REVIEWED_BEFORE_TICK-format), drift 50/54 then 45/54 IN-STEP (code drifts filed 485 T77-T80, T82); docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/COMPILER_RUNS_SUPERVISED.md - FROM-SCRATCH conversion 1 of 5 (485 T67): builder at most 23 min for conversion and citing together (the split unmeasured), about 42 min and about 589k tokens close-out checks plus 313k in 3 fix rounds, 2 main-session turns, 16 rule-citation lines plus 1 bare (refs.json 17), 0 duplicates, format runs 15-7-9 then the arbiter's continue (ask:COMPILER_RUNS_SUPERVISED-format), quiz PASS, drift 16/17 IN-STEP (CEILING MISLABELED, filed T84), scope waived (ask:t67-procedure-close); docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/WAIT_BOUNDED_BY_PRODUCER.md - FROM-SCRATCH conversion 2 of 5 (485 T64, T35 absorbed): builder 28.4 min (conversion about 9, citing about 4, checks about 15; 19,399k tokens, 18,890k cache reads), about 59 min and about 1,367k tokens close-out (633k checks, 733k in 9 fix rounds), 2 main-session turns, 17 sites (refs.json 15 -> 21), 1 duplicate set (NO_POLLING's 5 rules, 6 citations dropped), format runs 21-9-6 then the arbiter's continue, quiz FAIL then PASS, drift 2 DRIFTED fixed in the text (485 T100), scope waived (ask:t64-procedure-close), hand-in refused at T35's tick (a procedure host has no section verdict); docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/POOL_TREES_KEPT_BUSY.md - FROM-SCRATCH conversion 3 of 5 (485 T65): builder about 23 min for conversion and citing together (its tokens unmeasured), about 82 min and about 1,020k tokens close-out checks plus 712k in 4 fix rounds and a hand-in resume, 1 main-session turn, 32 rule citations in 20 files (refs.json 4 -> 32), 3 owners' duplicates filed (T95-T97), format runs 31-29-17 then the arbiter's accept (ask:POOL_TREES_KEPT_BUSY-format), quiz PASS, drift 30/32 IN-STEP (doc count DRIFTED fixed, full.rs CANNOT-TELL filed T112) then 5/5, procedure-close at its first run, hand-in through three base moves; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/TASK_TICK_BRANCH.md - FROM-SCRATCH conversion 4 of 5 (485 T66): builder about 17 min for conversion and citing together (about 2,332k tokens), about 134 min and about 1,078k tokens close-out checks plus 3 fix-round tasks (T106, T111, T118; T111 and T118 about 1,699k and 1,465k), 6 main-session turns, 26 citation lines in 25 files (2 bare given rules), 0 missed, 0 duplicates, format runs 22-9-16 then the arbiter's continue (ask:TASK_TICK_BRANCH-format), quiz PASS, drift 24/26 IN-STEP (2 code DRIFTED, to T119 and T103), scope waived (ask:485-T66-procedure-close-paths), procedure changes filed T121; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/GUARD_MESSAGE_TERSE.md - FROM-SCRATCH conversion 5 of 5 (485 T68): builder about 32 min for conversion and citing together (about 349k tokens), about 169 min and about 596k tokens close-out checks plus 3 fix-round tasks (T117, T122, T124) and T113's review rule (T117 about 1,580k, T124 about 1,198k, T113 with T122 about 2,679k), 5 main-session turns, 28 citations in 25 files at the hand-in (2 rewritten, refs.json 31 after T113), 0 missed, 0 duplicates, format runs 23-9-7 then the arbiter's continue (ask:GUARD_MESSAGE_TERSE-format), quiz PASS, drift 28/31 IN-STEP (2 code DRIFTED and 1 CANNOT-TELL, to T125), scope waived (ask:485-T68-scope-paths), procedure change filed T126; docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-16/citation-trials/ - the second round (485 T136-T140) on the changed close-out (no quiz, verdict-apply, slim bundles, the scripted close-out), each conversion's figures file as its close-out writes it
command: make process-refs IDENT=GATE_PREFLIGHT_FIRST
falsifier: a trial's close-out costs more than its citation step twice running after the procedure changes trial 1 filed (the close-out is the step to cut, not the citations), or a site the step missed is found after a trial closes
threshold: either, once (GUESS)
cost: one builder and one close-out per converted decision
last-audited: never
cadence-days: 14
---
485 T23 wrote the citation step into `docs/process/procedures/process-decision-conversion.md`; 485 T24 ran it on
GATE_PREFLIGHT_FIRST (trial 1). The GM's words: `F486/request.md`, the 2026-12-13 entries. Trials
2-5 (NO_POLLING, COORDINATOR_KEPT_AWAKE, TASK_TICK_BRANCH, PLAN_REVIEWED_BEFORE_TICK) add their figures files here.

The second round's trials 1-3 (490; figures: `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-18/citation-trials/`) - **adopted**: trials go on one at
a time, at most ten (five until the GM's words of 2026-12-19), the rollout waiting on the GM's go. Trial 3's conversion alone took 54 min and 5.3M agent tokens; its close-out
was the cost, so 490 T68, T72, T77, T79 and T80 changed it before trial 4 (490 T81). Trial 4 costing more than that reopens it.

Trial 4 (490 T81, BUILDER_TREES_FROM_POOL; figures: `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-19/citation-trials/`, its `-detail.md` the right
ones) - **adopted**: one more trial, after two fixes. It took 80.8 working min, 183 turns and 12.3M tokens, more than trial 3. Tests run
for two saved data files took 21 min, and two drift fix rounds by builders 22 min and 2.6M tokens; a 490 task each ends them.

Trial 5 (490 T92, CONFLICT_MARKERS_NEVER_STAGED; figures: the same folder) - **adopted**: trial 6 runs after the close-out's fixes. It took
48.2 working min, 119 turns and 6.9M tokens, against trial 4's 80.8, 183 and 12.3M for a decision of like size (16 sites and 16 drift
claims each; 5 rules against 2). 490 T91 ended the text's fix rounds by builders (trial 4: 22.2 min, 2.6M tokens; here none). What its size
does not explain: 13.1 min of checks run for saved scripts (490 T95) and 5.1 min and 0.6M tokens of stops in the close-out (494 T62,
495 T20, T21). The text a close-out writes after its last format run went unchecked: 5 of the 12 findings 494 T61's check drew on
trial 4's decision stood in such text (495 T22). Not a success, so the count of three starts at trial 6.

Trial 6 (495 T23, REVIEW_OWED_ON_OCCASION; figures: the same folder) - **adopted**: trial 7 runs after 495 T24, T25, T29, T34 and T35. It
took 63.1 working min, 156 turns and 10.6M tokens for 9 rules and 65 sites: 0.97 min and 163k tokens a site, the least of the six. What
its size does not explain: a builder that met the context cap with nothing written (up to 7.9 min and 4.1M tokens, T25), a builder round
for one comment line (13.6 min, 1.1M tokens, T34), tools built for a read of the knobs (about 4.9 min, T35) and 75 repeated
`untested_by_design` entries (22,689 bytes, T29). Not a success: the count of three starts at trial 7.

Trials 8 to 12 below are restated under the GM's ruling of 2026-12-21 (`F500/request.md`, 'what counts
as a procedure fix'): a trial fails only on a fix to the conversion procedure or to a general fault every conversion would keep meeting;
a fault in the converted decision's own code or sites is the trial working.

Trial 8 (495 T52, PLAN_LINTED_BEFORE_REVIEW) - **adopted**: trial 9 runs after 495 T60 and T61. Not a success, both general faults: the
scope check refused a test the conversion cited, and said so only after every review had passed (T60), and the conversion builder read
so much before it wrote that it passed the 300,000-token cap (T61, trials 7 and 8 both).

Trial 9 (495 T62, RUST_FORMATTED_ON_COMMIT; figures: `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-20/citation-trials/`) - **adopted**: trial 10 runs
next. It took 43.5 working min, 96 turns and 6.6M tokens. Its close-out found no code fault and no drift in 12 claims. Not a success:
its builder met two general faults, the pre-commit format hook finding no rustfmt off the PATH (495 T65) and the scope check misreading
an extensionless script's comment form (T66).

Trial 10 (495 T68, LANE_HOLD_RELEASED; figures: the same folder) - **adopted**: trial 11 runs after 495 T71. It took 35.3 working min,
109 turns and 6.9M tokens, the first built by a light builder. Not a success: a light tree refused the conversion's `measurements.jsonl`
(T71), a fault every conversion in a light tree would meet. The drift check's finding of the code reading any session as the
coordinator's (T74, T75) is the trial working.

Trial 11 (495 T77, SPEC_LINTED_BEFORE_REVIEW; figures: `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-20/citation-trials/`) - **adopted**: trial 12
runs after 495 T87's dry run. It took about 101 working min, 219 turns and 13.5M tokens, of which the conversion alone 19.7, 36 and 7.1M
(the record's 122.0 min is the wall clock, its tokens leave out the first close-out run). The rest is what went wrong: promotion ejected
it over a test seed (repair r663, 495 T85), a light tree turned its fix round back (497 T73), so a second builder spent 35.4 min on the
hand-in, and the close-out stopped twice (T84). Not a success: the general faults are T80, T84, T85 and 497 T85; process-drift's
finding of the code beside its text (T81, T82, T86) is the trial working.

Trial 12 (495 T97, HOUSE_STYLE_CORRECTED) - **adopted**: trial 13 (500 T04) runs next. Not a success, both general faults: the close-out
stopped at 495's task cap with no successor feature to file in (500 opened as that successor), and at the house-style check reading a
quotation in a generated record, the process claims record's escaped quotation marks (500 T03). The code and sites it found (495 T98,
T99, 500 T01, T02) are the trial working. So none of trials 8 to 12 is clean, and the count of two or three clean in a row starts at
trial 13.

The tools run over all 88 unconverted decisions at once (495 T87, 2026-12-20;
`F495/measurements/2026-12-20/495-t87-conversion-dry-run/results.md`) - **adopted**: three new faults, filed as 495 T90, T91 and
T92, reach 13 decisions; 75 met no new one. T80 and T85, open when it ran, reach up to 69 and 9. The close-out was not run, so its faults are still
met a trial at a time.

Trial 14 (500 T22, LANDING_TAKES_FINISHED_WORK; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-21/citation-trials/`) - 38.5 working min, 142 turns and 8,952,635 tokens, builder and
close-out together; not yet judged by the session.

Trial 13 (500 T04, BUILDER_CONTEXT_CAP; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-21/citation-trials/`) - 96.4 working min, 184 turns and 16,365,847 tokens, builder and
close-out together; not yet judged by the session.

Trial 15 (500 T33, FEATURE_FILED_WITH_GM_APPROVAL; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-22/citation-trials/`) - 80.7 working min, 127 turns and 6,115,697 tokens, builder and
close-out together; not yet judged by the session.

Trial 16 (500 T50, SYNC_IN_LOCK_BOUNDED; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-22/citation-trials/`) - about 144 working min, 278 turns and 24,401,025 tokens, two builders
and close-out together; not yet judged by the session.

Trial 17 (500 T58, EXPENSIVE_RUN_NOT_REPEATED; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-22/citation-trials/`) - 154.7 working min, 157 turns and 11,463,546 tokens, builder and
close-out together; not yet judged by the session.

Trial 18 (500 T59, LANDING_ONLY_IN_LANE; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-22/citation-trials/`) - 123.3 working min, 137 turns and 9,020,185 tokens, builder and
close-out together; not yet judged by the session.

Trial 19 (500 T60, DISK_SWEPT_BY_AGE; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-22/citation-trials/`) - 176.6 working min, 188 turns and 12,947,059 tokens, builder and
close-out together; not yet judged by the session.

Trial 20 (500 T61, COVERAGE_FLOOR_FULL; figures:
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-22/citation-trials/`) - about 195 working min, 254 turns and 20,755,004 tokens, two builders
and close-out together; not yet judged by the session.

Each later trial stands in a file of its own, `docs/process/audits/citation-trials/<feature>-T<n>.md`, so that two close-outs at once
never write one place (500 T89, 2026-12-22).

When the trials end (the GM, 2026-12-19: 'two or three successful conversions in a row that don't require major fixes before we think
we're good for the rollout'; `F490/request.md`): three in a row (the
session's choice within his two or three, GUESS), each leaving 'no obvious problems or improvements afterwards', or the twentieth trial (ten until the GM raised it to fifteen on 2026-12-19 and twenty on 2026-12-20). Cost
is no fixed bar (the GM, the same night: some conversions 'might be inherently more work'): each trial's minutes and tokens are read
beside its decision's bytes, rules and sites cited, and time spent on what its size does not explain is a problem to fix. None of trials 1-12 counts toward the three.
