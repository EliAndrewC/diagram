---
kind: adopted
title: a procedure task's close-out run once - the saved close-out workflow
for: the coordinating session spends one Workflow call and one wake on a conversion task's close-out, and no agent spends turns on its fixed order, because a script runs the close-out's judgments as typed agents and branches on their structured verdicts
measured: unmeasured
measurement: none yet - the before is five close-outs run by the close-out-cycle agent (485 T56), its own turns 25% of their cost (7.4M of 29.2M weighted, 85-142 turns each, scratchpad closeout-cost.md, 485 T133's line); the after is the next close-out the workflow runs (485 T136), each dispatch's minutes, turns and cost-weighted tokens set beside those figures in docs/records/measurements/2026-12-16/
first-audit: 485 T136's close-out, the first this workflow runs: its runner steps' weighted tokens against the close-out-cycle agent's 7.4M over five
command: make rust-test CRATE=rust/guard ONLY="guards::workflow_hooks::tests" (the saved close-out alone dispatches its listed types); make rust-test CRATE=rust/gate/crates/wait_reply ONLY="wait_reply::tests" (the script dispatches each type by name, takes the task first, runs no quiz)
falsifier: a close-out workflow run that ends STOPPED on a step the old agent's judgment would have passed, or its runner steps' weighted tokens per close-out not falling below the old agent's turns' share
threshold: two STOPPED runs a week finished by hand (a GUESS); the runner's tokens above half the old agent's 1.5M a close-out (a GUESS); close-out-runner on sonnet at medium effort is a GUESS tier, unmeasured
cost: per close-out one runner agent (sonnet, medium) per mechanical step, each reading only its step's prompt; the judging agents' own cost unchanged
last-audited: never
cadence-days: 14
covers: .claude/workflows/close-out.js
covers: .claude/agents/close-out-runner.md
covers: standing orders of .claude/workflows/close-out.js: the task taken in first; process-format under its stopping rule, each fix round the verdict-apply step, its set-aside findings completed from the code by the fix-reader and applied once more, what that leaves a filed builder's (490 T68); the third run's findings sorted new ground or old, old to the round arbiter; no decision quiz; the triage and process-drift, their first pass read beside the first format run and run again after the format runs where a fix was applied, the claims whose fix is code filed as one task a source file and settled for the close, its task named in history.md by a runner step, one an open task holds by the fix-reader's answer settled by that task and not filed (500 T87), one whose fix is the text applied by verdict-apply and the fix-reader, a builder taking only what they leave and a MISLABELED citation, then the arbiter, a finding of effect none listed and starting no second run (490 T80, T91); a filing refused at the task cap or as Closed made again in the successor the refusal names, each id kept with its feature (494 T62); each judge sent its bundle by path, a reply that judged nothing asked for once more and then a stop; a card's size alone owed no builder; a fix round filed once, its brief the step a resume reruns, and handed in with its builder's guard reason; a resume given each stopped step (490 T77); make procedure-close and the tick, the ledger rows by SUBJECT=, the figures, beside the record in a held tree; mechanical steps with no judgment between them one runner's call, each rerun by its name; the ident alone checked between the rounds and the whole tree once, a red that is neither the ident's nor in a changed file passed over, then the one make file-staged COMMITTED=1 (500 T46); a one-line return
covers: HELD_S
---

485 T133. The GM, 2026-12-16 (`F485/request.md`, "2026-12-16, the GM (on the close-out cost
measurement)"), approved scripting the sequence. 485 T56 had moved the close-out from the main session into one defined agent, the
`close-out-cycle`, which dispatched and waited in its own turns; its order was fixed, yet its turns were a quarter of five
close-outs' cost. The script holds that order as code: each judgment (`process-format`, `verdict-apply`, `claims-triage`,
`process-drift`, `round-arbiter`, a fix round's `builder`) an `agent()` of its type returning a structured verdict, each branch a
condition on it, and each `make` a `close-out-runner` step, since a Workflow script reaches no shell. The Workflow guard lets this
saved file alone dispatch those types (`workflow_hooks.rs`, `CLOSE_OUT_TYPES`).

Weighed and not taken: the close-out-cycle agent kept (its turns are what is cut); the mechanical steps as one Rust command (each
step's prompt is built from the judgments' replies, so the script still needs one shell call per step, and the runner is that
call); the check-wave route (its units are known before the run, a close-out's prompts are printed mid-run).

The reading at once (2026-12-24). The GM asked why the final check ran one agent at a time (`F503/rulings-2026-12-24.md`, "The
close-out's final check run in parallel (2026-12-24)"). The 24 close-outs of the night before took 31, 41 and 83 minutes (10th, 50th
and 90th percentile), 26 to 74 agents each, never two at once. Taken: the first format run and claims pass judge the handed-in text
at once, the code faults are filed beside the fix-reader, the figures are written beside a held tree's record, and mechanical steps
with no judgment between them share one runner. Kept in order: every fix, naming and filing, since each edits what the next review
reads, and the second claims pass, held until the format runs end so that it reads their last text. Weighed and not taken: that pass
beside the second format run, whose fixes would leave a claim no fix round; process-drift split over several judges, as one reads a
whole bundle in 0.7 min. Expected from those runs' own step times: about 5 minutes less at the median, about 8 where the format runs
now read what the closing run read. What reopens it: a claim or a format finding recorded on text a later fix moved, or a median
that has not fallen by 4 minutes over the next 20 close-outs (a GUESS).

Known limits: the per-dispatch guards a hand dispatch meets (bundle, owed, freeze, round caps) do not see the script's calls - its
stopping rule and caps are its own conditions; a builder's brief built mid-run passes the brief guard unread, as any interpolated
prompt does; a second run on the same task while one runs is not refused (485 T63's limit, kept).

`HELD_S`, one day, a GUESS (`rust/gate/crates/task_add/src/task_add/close_out.rs`, S2255): how long a fix round waits for its close-out's brief before the
ranking offers it. Too short where a round is handed out while its close-out is still at work, too long where one whose close-out died stands that day.
