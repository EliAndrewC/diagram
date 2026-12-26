# From-scratch conversion 3 of 5: POOL_TREES_KEPT_BUSY (485 T65, 2026-12-15)

<!-- PROCESS: NONE -->

This was a FROM-SCRATCH conversion, the third of the GM's five (485 T64-T68). Its builder converted the old-layout
`decision.md`, a guard-table row that held four idents' rules, into the new layout and cited the rule sites in one task. The
close-out ran as one `close-out-cycle` dispatch in the builder's held tree b2, before the hand-in: the tick refuses a
procedure task until its close-out row is written. The figures come from these sources:
- the builder's report (`.git/l7r-reports/485-T65.md`);
- its source notes (`.git/l7r-handoffs/485-T65-sources.md`, with fix rounds 1-4 appended);
- the close-out's agent replies (`.git/l7r-close-out/485-T65-*.md`);
- the quiz run's `tokens.tsv`;
- the close-out's command times.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the run, from the first brief to the hand-in | about 107 min (19:39Z to 21:26Z) | BRIEF_AT, and the hand-in builder's last transcript line |
| the builder: conversion and citing together | about 23 min (19:39Z to its hand-in try at 20:02Z) | BRIEF_AT, and the event log's `builder-done` tick refusal at 20:02:23Z. The report says "about 19:05Z to 20:02Z, about 57 min", which BRIEF_AT and the tree's hold (19:38:52Z) contradict |
| the conversion alone, apart from the citing | not measured | the report's split (reading about 20, writing about 15, citing and checks about 22) sums to its own 57 min, not the 23 measured |
| the close-out, from the first bundle to the hand-in | about 82 min (20:04Z to 21:26Z) | the close-out's command times |
| process-format runs 1, 2 and 3 | 7.5, 8.0 and 8.4 min | each agent's duration_ms |
| fix rounds 1, 2, 3 and 4 | 5.2, 16.1, 7.0 and 3.0 min | each builder's duration_ms |
| the hand-in resume (a base-move conflict) | 5.3 min | its duration_ms |
| round arbiter, ask:POOL_TREES_KEPT_BUSY-format | 2.1 min | its duration_ms |
| the quiz: writer, reader, no-history, grader | 392, 51, 39 and 47 s | the quiz run's `tokens.tsv` (wall_s) |
| process-drift runs 1, 2 and 3; the claims triage | 113, 12, 17 and 8 s | each agent's duration_ms |

## Tokens

Each figure is the dispatch's transcript usage (`subagent_tokens`) as reported when it finished.

| dispatch | tokens |
|---|---|
| the builder | not measured: the report says "not read", and `make task-time F=485 SINCE=2026-12-15T19:39Z` prints no line for T65 |
| process-format runs 1, 2 and 3 | 142.5k, 147.6k, 169.9k |
| fix-round builders 1, 2, 3 and 4 (resumes of T65 in b2) | 149.7k, 169.1k, 164.2k, 119.5k |
| the hand-in resume | 109.4k |
| round arbiter, ask:POOL_TREES_KEPT_BUSY-format | 44.3k |
| quiz: writer, reader, no-history, grader | 126.2k, 43.1k, 28.2k, 25.3k (`tokens.tsv` counts input with cache reads: 2,026.9k, 100.6k, 70.6k, 63.5k) |
| process-drift on the 32 citations, on the 2 the fix round moved, on the 3 the triage named | 185.1k, 48.8k, 43.2k |
| the process claims triage (after fix round 4) | 16.0k |
| the close-out's checks, total | about 1,020k |
| the close-out's fix rounds and the hand-in resume, total | about 712k |

## Sites

- Found at the hand-in try: 31 rule citations in 19 files (refs.json 4 -> 31):
  - 13 Rust files: builder_queue.rs (shared and gate), builder_queue/idle.rs, pool_idle_hooks.rs and its full.rs, briefing.rs
    and paused.rs, pool_hold.rs, pool_hold/run.rs, handout.rs, base_refused.rs, clone_refused.rs, tiers.rs, lane
    dispatch/run.rs, and watchdog.rs (the pointer `wake_elsewhere`);
  - the Makefile's 7 targets (queue, queue-add, pool-hold, pool-pause, pool-resume, pool-run, builder-next);
  - scripts/container/builder-brief.md.

  1 citation was removed (pool_idle_hooks/lane.rs: the lane rule is COORDINATOR_KEPT_AWAKE's). After the fix rounds there
  are 32: fix round 2 named a new rule, `run_list`, cited it at builder_queue/policy/run.rs, and moved pool_hold/run.rs's
  citation and the Makefile's `pool-run` citation to it.
- Left uncited: twice.rs, amending.rs and handover.rs in pool_idle_hooks/. They hold behaviors no ident owns (filed 485 T98).
  Not sites: the hook suites and tests, and the audit `docs/process/audits/pool-idle-queue.md`.
- Missed:
  - pool_hold/reviewer.rs (477 T283, a process reviewer's note read as a hold). Found by process-format run 1's
    tested_behaviors_stated finding. Fix round 1 wrote the rule into `decision_clears` but left the site uncited.
  - builder_queue/policy/run.rs. Found by process-format run 2's behavior_named finding, which made `run_list` a rule;
    fix round 2 cited it.
- Code drift: the pool_idle_hooks.rs module doc gave the builder count as 3 where the decision and `BUILDERS` say 4.
  process-drift found it (DRIFTED) and fix round 4 corrected it.
- Duplicates: 3 owners not yet converted, each filed and pointed to from the card:
  - the builder count, owned by MEASURED_MAX_BUILDERS (T95);
  - the ranking and `SCHED_OK`, owned by BUILDER_SCHEDULING_POLICY (T96);
  - the lane hold, owned by LANE_HOLD_RELEASED (T97).

  1 pointer, `wake_elsewhere`, is cited after its owner at watchdog.rs. Two more were found in the close-out:
  - the escape floor, owned by GUARD_ESCAPE_STATES_REASON (process-format run 1, quantities_stated), now pointed to from
    the card;
  - the memory line, which no ident owns (filed T101).

## The checks

- process-format found 31, 29 and 17 findings. All were on the directory, except run 2's request that `run_list` be cited.
  - Run 3's findings were classed by whether their quoted words stood in an earlier run's bundle:
    - 10 fell on text the fix rounds wrote (new ground);
    - 7 fell on text runs 1 or 2 had seen. These went to the round arbiter, which ruled `accept`
      (ask:POOL_TREES_KEPT_BUSY-format): one fix-round builder for all 17, with no fourth run. Its reason: each run samples
      a large test suite afresh and finds a new gap in sentences an earlier run passed.
  - Fix round 3 fixed 14 of the 17 in the text. It filed the other 3, whose incidents the source notes lack, as T108-T110.
- Quiz: PASS (`measurements/quiz/2026-12-15T21-08-28Z`), 11 questions, 6 scenario and 5 history.
  - The reader scored 9 right, 2 cannot tell, 0 confidently wrong.
  - The no-history control scored 5 right, 5 cannot tell, 1 confidently wrong.
- Process claims triage, first run: NONE (535 claims read, 70 owed nothing).
- process-drift on the 32 citations: 30 IN-STEP, 1 DRIFTED, 1 CANNOT-TELL.
  - DRIFTED: the module doc's count, fixed in fix round 4 (comment only).
  - CANNOT-TELL: full.rs. At the builder count the Stop passes before it asks any pick, while `builder-tree` lets an owed
    repair's own handout past. Fix round 4 found from the code that the two disagree. why.md now says what the code does,
    and the disagreement is filed as T112.
  - The reply also held a VERDICT line keyed to no claim in the bundle (`full.rs ... @0`). `make claims-checked` recorded
    all 32 and exited 1 on that line.
- After fix round 4:
  - the 2 claims whose text moved were rechecked: 2 IN-STEP;
  - the claims triage reran: 3 TOUCHES (full.rs, handout.rs, idle.rs), 27 cleared;
  - process-drift on those 3: 3 IN-STEP;
  - a last triage was NONE (102 owed nothing).
- `make procedure-close` recorded the row on its first run, with `RULED=ask:POOL_TREES_KEPT_BUSY-format`. No scope refusal
  followed: the 13 Rust files outside the queue entry's files= each cite the ident.
- The hand-in (`make builder-done`, run from b2) first stopped on a moved base. The base moved again twice. A builder
  resumed to resolve the conflicts:
  - tasks/02-t61-to-t87.md, added on both sides;
  - a duplicate tasks/03 part;
  - claims-index.json and claims-blocks.json, merged key by key;
  - two refs.json files reported lost when only out of date (filed T115).

  The work was handed in as 5703b5066f on staging.

## Changes the run shows the procedure needs

- The printed `make builder-brief` block resent for each fix round is refused by the prompt-prefix guard from the second
  round on. Each resend needed `AGENT_PREFIX_OK` (filed T116).
- close-out-cycle.md step 4 routes a DRIFTED claim to a fix round but gives no route for CANNOT-TELL. Here it cost a
  fourth fix round, past the stopping rule's two, plus a rerun of the triage and claims-bundle, which named 3 TOUCHES
  (filed T116).
- process-drift wrote a VERDICT line keyed to no claim, and `make claims-checked` exits 1 on it even though every claim
  was recorded (filed T116).
- A corrected `//!` doc line in a guard file is refused as newly written. `make comment-form-fix` turns it into a `//` line
  inside the `//!` block, which rustdoc leaves out (filed T116).
- The hand-in after the close-out met three base moves. The conflict resolution regenerates refs.json files, and a file
  regenerated back to the base's text is reported as lost work (filed T115).
- `make task-time` prints no line for a task not yet landed, so the builder's tokens go unmeasured, as in T67 (filed T116).
- As in T67, the mirror guard refuses saving the verdict beside its bundle, so the replies stayed under
  `.git/l7r-close-out/` and the triage replies under `/tmp/l7r-check/`.
- history.md stands at 19,939 bytes against the 20,000-byte bar. T108-T110's entries need room made or a split.
- `make ledger-owed AGENT=` wrote 0 rows, because the hand-in wrote the task's rows. The round arbiter's ruling was already
  committed in the coordinator's tree's `arbiter.jsonl` (58680b546c).

## Main-session turns

The close-out cost 1 main-session turn: this dispatch. That is the expected count, and the run needed no resume.
