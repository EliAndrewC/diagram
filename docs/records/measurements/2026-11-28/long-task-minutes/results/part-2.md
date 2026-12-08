# Where the long tasks' minutes go (measured 2026-11-28, from the record, no new build) - part 2 of 2

Part 2 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## 3. Across them: what scales with the task, and what is avoidable

**Scales with the task (the work):** the first builder's reading (61.8 min; median 6.8, 4.9 to 9.7); code and tests (147.0; median
15.2; largest T120's 31.3); one green check run a builder (first-tier runs take a median 1.2 min, largest 11.4, 123.0 min over the
77 timed); the plan section (49.3); the first review round (reviewer minutes a round 1: median 4.3, 1.8 to 8.3).

**(a) Re-runs after a red check.** 90 first-tier runs, a median 8 a task (5 to 17) against the floor sample's 1 to 3; 26 seen red
(12 unseen). Red result to next result: **67.7 min, median 1.6, largest 11.3** (T120's closing half, a test red with other work
beside it). By the red run's kinds: test alone n=4, 17.4 min (largest 11.3); lint alone n=8, 15.8 (median 1.2, largest 5.8);
lint + format n=4, 14.8 (largest 6.2); format + audit register n=2, 6.5; format alone n=3, 5.0 (largest 3.1); coverage (run by
the builder) n=2, 2.9; three mixed runs 5.3. Format is in 11 of the 26, lint in 15. Avoidable by tooling: the format share (5.0
alone; inside mixed reds it cannot be split) and the audit-register entry a new knob or guard owes (3 runs). Lint and test reds
scale with the code.

**(b) Plan-review rounds past the first.** All 10 task sections (the nine and T155) went to review after their code was built (round 1 dispatched at
a median builder minute 42.5 of the task, 21.9 to 55.5); **7 of 10 first rounds were BLOCKED** (T104, T101, T143, T120, T155, T152,
T153), against 0 of 6 in the floor sample. Every block was a decision ruled "a narrowing, not legitimate" against the GM's words or
the spec; none was about prose form. What each changed (the builder's report):

| block | what the reviewer ruled | changed | BLOCK to round-2 dispatch (builder min) |
|---|---|---|---|
| T104 | a mixed bundle passed a class pick; a read error passed a start silently | CODE (both), then prose | 26.5 (10.3 before the cap, 16.2 in the successor) |
| T101 | a second feature's ready group left out of the push | CODE (five files and a guard file) | 7.9 |
| T143 | one `make owe` released every deferred line of a turn | CODE (n lines owe n items) | 8.3 |
| T120 | a coverage red could still eject a change through a halving | PROSE + SCOPE: the cases filed as defects (T156, T165) and the landing set grown from T120 + T155 to four tasks; no code (a `make task-add` and one scripted rewrite of the section) | 1.7 (after a 7.7-minute wait on the verdict) |
| T155 | the fix-up's hand-in asked no first pass; T168 left out of the one landing | open at the builder's cap: asks CODE + SCOPE (the set becomes five) | - |
| T152 | `make lane-wait` quiet under a stale hold; another guard's prompt notice dropped | CODE + SCOPE built inside the task (the wake; T158 "built here"; T154 was already the brief's job 3) | 15.2 |
| T153 | a restart by stop-and-spawn let a `make lane-stop` miss the new runner | CODE (restart in place) - "a stop that does not stop" | 6.8 |

  Six resolved blocks: **66.4 builder minutes of rework, median 8.1, largest 26.5** (T104's, which crossed a builder boundary and
  holds 5.3 min of its successor's reading, counted again in (c)), plus
  18.0 reviewer minutes of round 2 (median 3.2; other work ran beside them). Five of seven changed code for a real wrong outcome by
  the reviewer's account; none changed only prose; three ADDED SCOPE (T120's set 2 to 4, to 5 if T155's block is met; T152 two
  mechanisms). 37.0 of the 66.4 sit in section 1's checks column, the rest in its review column. `make decide` refused 11 runs (51 findings counted, the figure-label family as in the floor record) before a dispatch:
  seconds each, 4.1 min of `make decide` in all. **The review is not the avoidable cost; its position is**: the
  record cannot say how much of the 66.4 was redoing built work and how much was work owed anyway.

**(c) A successor re-reading what the first knew.** 16 successors: first turn to first tracked edit **53.2 min, median 3.1, largest
7.8**; 1,026k tokens read before that edit (median 59k, largest 135k), each on top of a 41k start. Their own advisor calls: 20
calls, 31.8 min (median 1.6, largest 3.0) - those made before the first edit are INSIDE the 53.2, so the two are not added. All 25
reports and handoffs: 16.0 min (median 0.3, largest 3.1). An upper bound for every successor avoided is therefore between 53
and about 100 minutes (7 to 14%), and the planned splits and the conflict builders could not all be avoided.

**(d) Ejection at the landing tier.** Eight ejections over these tasks (T107 x3, T101 x2, T129, T130, T153). And `make
builder-done`, the builder's own door: 20 runs seen, 7 refused or stopped - a conflict 4 (T107's first, T101's re-apply, T130 twice:
the second because `make` could not parse the conflicted Makefile), another task's open arbiter fix 2 (T101), a file past its
line cap 1 (T153, `run.rs` at 1,018 lines); the hand-in step is 56.6 min in all (median 5.5 a task, largest T130's 13.9). Gate minutes are NOT on the builder's clock: T130's red gate ran 17.4 min, T153's 5.6. On the builder's clock, the five
repair or integration builders: **91.3 min, median 17.3, largest 26.7**. By cause (two kinds, not to be summed as one):
  - a conflict or a stale base: 3 builders, 66.6 min (T101 26.7 and 22.6, T107 17.3) and 4 of the 8 ejections. Only the re-apply
    builder (22.6) was record files alone (`plan-review.json`, the ledger, `tasks.md`, `plan.md`); T107's r13 also held a
    `cover.rs` import and a defect it fixed in passing; T101's integrate builder also fixed a compile break against T125 and
    its 26.7 holds the 15.0-minute wait counted in (e);
    elapsed from the ejection to that repair's hand-in: T107 97 min. T147 and T149, landed the same evening, fix two of these merges.
  - coverage, one or two unreached lines: 2 builders, 24.7 min (15.5, 9.2); ejection to landed 28 and 15 min elapsed. T120's
    batch fix-up is the change already chosen for this.
  - T129's ejection ("inferred: the record names none") and T107's r18 (another task's open arbiter fix) cost no builder and
    9 and about 40 elapsed minutes.

**(e) Waits.** The coordinator: 24.3 min over 12 gaps (above). Build slots (`tt.txt`, the five landed): T104 5.2, T107 4.8, T129 1.1,
T101 0.6, T143 0. Cross-task waits on the builder's clock: T101's integrate builder held 15.0 min for T77 to land; T104's hand-in
step ran 9.6 min; its closing half reports about 4 minutes waiting for a build slot behind a landing.

**(f) The size of the task.** One piece of work in two of nine (T153, and T129 as one guard with three rules); the rest hold 3 to 6
mechanisms, and T101 was found to be two tasks by its first builder. The three tasks with 5 or more mechanisms (T101, T120, T152)
are the three longest on the builder clock (123.6, 112.6, 83.4) and hold 11 of the 25 builders.

## 4. The ranked changes (minutes these nine tasks would have saved; ranges; they overlap - do not add them)

| # | change | saved here | gives up | kind | measured after by |
|---|---|---|---|---|---|
| 1 | **The shared record files stop conflicting**: `plan-review.json`, `plan.md` sections, `tasks.md` and the ledger merged by rule at hand-in and carry (T147 and T149 began it), and a hand-in never committed on a stale base | 23 to about 50 builder min (the re-apply builder's 22.6 was record files alone; the other two integration builders, 44.0, less the 15.0 wait, also held code conflicts that would remain); elapsed: up to 97 min of T107's 350 and about 45 of T101's 72 | nothing known | plain tooling | conflict ejections a change; elapsed hand-in to landed, median and largest |
| 2 | **The decisions reviewed before the code is built** (the section's decisions written and sent at the START of a build half, the build running beside the review; the section's figures added at the close) | 0 to 66 builder min (the six blocks' rework; the record cannot split redo from work owed anyway), and the two successors a late BLOCK pushed past the cap (T104, T155) | a second, short round when the build changes a decision; a review of intentions, not of measured results | the same review, moved earlier - scheduling, but it changes WHEN something is reviewed: the GM's word | BLOCKED first rounds a task; builder minutes from a BLOCK to round 2; elapsed brief to landed |
| 3 | **A task sized to one builder**: at filing, a task with more than about three mechanisms split into separately landable tasks (T101, T120, T152 here) | part of (c)'s 53.2 + 31.8 + 16.0 min; the four cap-forced endings; T101's first 20-minute builder | each piece pays the 6 to 9 minute floor and its own landing, more pieces touch the same files (so do change 1 first), and here the large tasks cost FEWER builder minutes a line - the weakest of the six | scheduling | builders a task; builders ended at the cap; changes reaching main an hour |
| 4 | **The message check inside the closing half** (the bundle built and judged before its stop, not after) | 16.9 builder min (6.5, 3.9, 6.5) and 7.2 of gaps, three builders | nothing; the closing half waits on the message check as it does on the plan review | scheduling | builders a guard task; elapsed closing-half stop to hand-in |
| 5 | **Format before every first-tier run, and the audit-register entry named when the knob or guard is added** | 5.0 to about 20 min (format alone to every red that held format), 11 of 26 red runs | nothing (the same checks, earlier) | plain tooling (the floor record's cut 5; 462 T586 is building it) | red runs by kind a task; first-tier runs a task (median 8 here) |
| 6 | **A cross-task hold never spends a builder**: a hand-in refused only for another task's open arbiter fix, or waiting for another task to land, is queued by the tool and retried | 15.0 min of wait (T101's integrate) plus most of closing half 2's 7.2-minute hand-in and the successor it forced; T107's r18, about 40 elapsed min | nothing known | plain tooling / scheduling | hand-ins refused for another task's reason; elapsed hand-in to landed |

Coverage ejections (24.7 builder min, 43 elapsed) are left off the list only because T120's batch fix-up, already building, is
that change; the advisor call (62.0 min, 9%) is the floor record's cut 4 and the GM's word.

## Not established here

- Why the two longest tasks of the window (462 T559, T565) were long.
- How much of a BLOCK's rework an earlier review would have saved.
- Whether 7 of 10 BLOCKED is the review working on hard tasks or a review that blocks whatever is large: every block read here
  names a concrete wrong outcome, but no one checked the six CLEAR-in-one tasks of the floor sample for missed ones.
- What the time in the lane was made of, minute by minute, for T104 (99) and T153 (55 before and after its ejection).
- The outcome of 12 check runs, and so the true red count.
