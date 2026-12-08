# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 7 of 7

Part 7 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## 461-PLAN

EPISODE: 461 PLAN - the feature's implementation plan (D1-D15), reviewed as 28 changed blocks before any task existed
ROUNDS: r1 11-27 16:57-17:04 UTC a04db190f06715144 BLOCKED (4 NOT LEGITIMATE); [17:09:13 ab70e4efd355bb786, a spec-fidelity-verify
  agent that declined: "I did not review this" - no round]; r2 17:09-17:17 a3df874fb2af2e6d8 BLOCKED (1); r3 17:18-17:20
  ac25c573c9f252064 CLEAR. Dispatched by MAIN (the coordinating session; fixes are its commits d607280945 and 81fc55edf1).
  CODE AT ROUND 1: none - plan.md was committed at 16:56 (d537f837f5), tasks.md did not exist until 17:31 (054d48a41c). A DESIGN
  review, not a task's. The JSON holds 3 BLOCKED rows for it (#0-#2) against 2 BLOCKED transcripts; I could not find a third reviewer.
1. RULED: r1 - four narrowings: D6's tripwire keyed to "a second red of the same change set" ("the tripwire can no longer fire
  there"); D7/D9 name no fresh agent for a twice-failed push or an arbiter-owed set; D5's batch "puts later hand-ins of that
  feature ahead of earlier hand-ins of other features"; D12's likeness test leaves out FR-010's machine load. r2 - the tripwire's
  stand-down for any run "carrying" L7R_LANE_BATCH is "an unrecorded escape from an existing check".
  WRONG OUTCOME (had the code been built to the round-0 plan): the lane's red-gate tripwire never firing (a task red, repaired, red
  again, never asks the arbiter); the coordinator doing integration in its own turns; hand-ins landed out of order; a by-hand
  `make land` with the variable set silent on every red. None existed: no code.
2. CLASS: PROSE-ONLY by mechanics (plan.md 119+22 changed lines, data-model.md 13+2, contracts/lane-cli.md 5+5, quickstart 13; no
  code) - COUNT APART: it is a design changed before code. What it changed is design of INTERFACE reach had it been built first
  (the tripwire's key in lane.jsonl's eject lines - by task, not by change set; D7's `integrate` repair entry kind; D5's batch
  composition; a LIKE_LOAD_BAND knob). LINES: code 0 / tests 0.
  HUNK: d607280945 plan.md D6 step 4 "a second red of the same change set" -> keyed by TASK (a repair handed in red again, one task
  ejected twice); D5 "every waiting hand-in of the oldest hand-in's feature" -> "the oldest hand-in plus the same-feature hand-ins
  straight after it"; 81fc55edf1: the stand-down only for a run in the lane's tree whose batch id is open in lane.jsonl.
3. DEPENDENTS: fixed before any task was written. Every later task is a dependent of the plan (T15, T17, T18 the tripwire by task;
  T14 the batch; T19 the integrate entry; T59 the likeness test), all built AFTER the fix. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE:
  not applicable to the GM's question as asked (this is the plan review, which he has not proposed moving); if it HAD come after
  those tasks: yes - T17/T18 (the tripwire's key and stand-down, their own design), T14 (batch forming), T59 (the load band).
4. EXPOSURE: NONE at the time (no code). Had it been built unreviewed: LIVE (the lane's own red path and batch forming).
  LIKELIHOOD: reds in the lane occurred on 2026-11-28 (results.md 3(d): eight ejections) - so the tripwire design would have been
  exercised; my judgment for the rest.
MINUTES (the coordinator's clock, mine): r1 verdict 17:04:36 -> r2 dispatch 17:09:13 = 4.6; r2 verdict 17:17:53 -> r3 17:18:51 = 1.0.
CONFIDENCE: high on class and on "no code"; the counterfactual in 3 is inference.

## 462-PLANBLOCKS

EPISODE: 462 PLANBLOCKS - 17 blocks of 451 task sections moved verbatim into 462's plan (T22, T300, T301, T49, T51, T541)
ROUNDS: r1 11-27 23:02-23:07 UTC a2a02ea6e023f9b45 BLOCKED (1 NOT LEGITIMATE of 12); r2 23:08-23:10 a5cd26464a08bea95 CLEAR.
  Dispatched by MAIN; the fix is its commit e8c191f62d (23:11). No code of these sections stood in 462 (moved designs of tasks not
  yet built there). Not a task's decision review.
1. RULED: T301's moved text says disk work "begins later ... ordered by time saved", "the reverse of what the GM asked for" on
  2026-11-27 ("the disk cleanup tasks to be a higher priority than most of the rest of that new feature"). WRONG OUTCOME: the
  builders' queue and `make task-start` (451 FR-013's performance-first rule) holding 462's disk tasks behind its performance
  tasks; the coordinator dispatching in the wrong order.
2. CLASS: SCOPE-ONLY (secondary PROSE-ONLY). No code in the fix: plan.md's Summary gained the GM's order (8 lines; 5 `451 T<n>`
  prefixes), and T549 was FILED for the tooling. LINES: code 0 / tests 0 in the block's fix.
  HUNK: plan.md Summary + "**The order of 462's work is the GM's of 2026-11-27, not any a moved section states** ... (462 T549)";
  tasks.md + T549.
  WHAT THE FILED TASK THEN DID (not this block's lines): T549 was built that night (1136054db4, 01:40 UTC: a `#! order=queue`
  header on queue.txt, builder_queue, set_down_hooks; 13 files, +393) and at 03:30 a spec amendment recorded "T549's override was a
  session's reading; the record's four rulings agree" (73cdf56342, 461 FR-011: a queue's own order ranks below the classes) - the
  follow-up the block spawned was itself overruled within two hours. T549 is still an open box (refs/l7r/done/462-T549 exists).
3. DEPENDENTS: nothing built on these blocks at the time. After: 461 T81/T82/T104 (the scheduling policy) rework the same queue
  order. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no (no code in the fix).
4. EXPOSURE: LIVE in kind (make builder-next / task-start order every dispatch) - the order it protects was being applied by the
  coordinator's queue.txt already. LIKELIHOOD: plausible, my judgment; the record shows the opposite risk realized (the override
  built, then ruled a session's reading).
MINUTES (the coordinator's clock, mine): verdict 23:07:05 -> r2 dispatch 23:08:02 = 1.0.
CONFIDENCE: medium - I read the fix's diff and the two later commits' subjects/stats, not T549's code or the FR-011 amendment whole.
