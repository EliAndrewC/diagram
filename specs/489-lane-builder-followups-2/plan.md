# Implementation Plan: a 100-task cap on a feature, a tool that moves a closing feature's open tasks into its successors, and 477 and 485 closed by it (feature 489)

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-16 | **Spec**: `spec.md` (FAITHFUL, round 3, 725c852a0d)

**Input**: `spec.md`; `request.md` at a65de9c3c2, its two sections: the first, which the spec cites as "the request", and "2026-12-16:
moving the open tasks while they are being worked", D11's. This plan names the spec's ids; it quotes the GM's words only in D11, from
the second section.

## Summary

Three steps, in this order (D1): (1) the cap in `make task-add` - a feature's 100th task refused, a Closed feature's every task
refused, the refusal naming the feature's successors or, with none, the two routes (US1, FR-001 to FR-003, FR-010, FR-013); (2) the
move tool, `make task-move`, with the task map it writes, `specs/task-map.tsv`, and one resolver every reader of a task reference
calls (US2, FR-004 to FR-006, FR-011, FR-012); (3) the session's procedure for the two moves (D11), 477 into 489 and 485 into 490 and the
further successors the move claims, and both features closed (US3, FR-007, FR-008); five of its steps are the session's answer to the GM's 2026-12-16 delegation of the how
(D11), which the request's note records him accepting, the rest is the plan's own, and closing 485 with 477 is the session's
choice the spec's Input names. The dispatch's fourth item, request.md
sliced for review and arbiter bundles, is not planned (D13). Task sections come with `make task-add`, after this plan.

## Technical Context

Rust: the `task` crate (`rust/gate/crates/task/src/task_add.rs` and `task_add/`, a new `task_move` module), the shared crate
(`rust/guard/shared/src/speckit.rs`, a new `speckit/moved.rs`, `builder_queue/`, `pool_hold`), the `plan` crate's review record
(`rust/gate/crates/plan/src/plan/record.rs`, read, not changed, D7), the guards in `rust/guard/src` and the Makefile. Tested by
`make rust-test CRATE=<crate>`, `make static` and `make done`.

What the code holds today (observed 2026-12-16, method: the files read at 9056675d88):
- `task_add/id.rs`'s `next_id` already reads every id a feature holds - its tasks.md, the rolled-over parts its index lists, the
  archive index, the same files on `main`, `origin/main` and `staging`, and the shared reservation - and keeps only the highest.
- `task_add/closed.rs` files a task into a Closed feature and says it (470 T153, "said, not refused"). FR-010 reverses that
  decision: a filing there is refused.
- A plan review is keyed by the section's text: `plan-review.json`'s `tasks.<T>.section_sha256` is the SHA-256 of the task's
  section, headings included (`plan/sections/digests.rs`), its decisions' ids are `<T>-D<n>`, and `block_reviews` key a block by
  its heading (`### T308 ...`). Any byte a move changes in a section changes its digest.
- A queue entry's `waits=` names a bare `T<n>` of its own feature (the format line of every `queue.txt`).
- `speckit::feature_dirs` keeps directories only, so a file in `specs/` is passed over by every walk of the features.
- The move has precedent with no tool: 475 took 463's open tasks and 477 took 468's and 470's, by hand, each renumbered by `make
  task-add`, its old id named first, its plan section moved with its headings renumbered, the old box closed "moved to <new>"
  (477 spec FR-002, FR-003). No code moves a task today (`closing_split.rs`, `own_split.rs` and `task_add/carried.rs` split or
  find, and move nothing).
- Feature numbers are claimed by `make claim SLUG=<slug>` under the host-wide lock.

## Performance bookends

- `make task-add`: the count (D2) reads only the text `next_id` already reads, so it adds no file read and no git call. Bookend:
  its wall time filing into a 98-task test feature, five runs before and after step 1; within 5% (a GUESS tolerance).
- The resolver (D5): one read of `specs/task-map.tsv` (about 166 lines after both moves: the spec's SC-003 counts, 101 open tasks in 477 and 65 in 485, observed 2026-12-16, method: distinct open boxes in tasks.md and its listed parts; more by any box D8 finds only in an unlisted part) a process. Bookend:
  `make builder-next` wall time, five runs before and after step 2; within 2% (a GUESS tolerance).
- `make task-move`: run twice, ever; no bookend.

## Constitution Check

- **I, II, III, VII, VIII, IX, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - the map is the one record of where a moved task is (D5); a successor is recorded once, in the
  closing feature's spec (D3).
- **V. Protecting the GM's writing**: PASS - no request.md is edited; a further successor's request.md is a copy (D9).
- **VI. Verify before reporting done**: PASS - SC-001, SC-002, SC-005 are tests; SC-003 is run on the moves (D11).
- **X. Code discipline**: PASS - red-green tests first, functions under 100 lines, files under 1,000 lines (`task_add.rs` is at
  935 lines, 899 at 9056675d88; observed 2026-12-16, method: `wc -l` at c7d75d4b0b and at 9056675d88: the cap goes in a module
  of its own, `task_add/cap.rs`).
- **XIII. No known regressions**: PASS - `make done` before and after each step; SC-003's scratch clone runs the lane with both
  closed directories removed.
- **XIV. Fix defects where you find them**: PASS - each task section's "Found and left?".
- **XVI. Do the literal thing**: PASS - built as the spec's FRs; the plan's choices are named as its own below.

## The reference search (the spec's Assumptions, run 2026-12-16)

Method: the Assumptions' `rg`, with `specs/477-*`, `specs/485-*`, `.git` and `target` left out of the tree, then grouped by top
directory; its `find`; `git for-each-ref`. Result (observed 2026-12-16, matches / files): `rust/gate/crates` 3,370 / 751,
`rust/guard/shared` 1,438 / 190, `rust/guard/src` 679 / 123, `docs` 2,848 / 215, `specs` 419 / 191; in the git common directory,
the 477 and 485 event logs and memory samples (`l7r-events/`), `l7r-lane/{lane,repairs,watchdog}.jsonl`, `l7r-lane/reviews/`,
`l7r-process-format/`, `l7r-events/reversal/477-lane-builder-followups.idx` and `pool-hold.json`. File names: `l7r-reports` 637,
`l7r-lane/agents` 505 (18 more in `agents/briefing`), `l7r-close-out` 92, `l7r-handoffs` 30. Refs: nine task branches (`task/477-`
six, `task/485-` three) and one base ref, `refs/l7r/base/477-T624`.

Widened, forms the Assumptions did not list: `refs/l7r/base/<feature>-T<n>` and `refs/l7r/done/<feature>-T<n>` (task_refs.rs); a
branch's cross-feature segment `<feature>:T<n>`; the event logs keyed by the feature's slug, `l7r-events/<slug>.jsonl` and their
`reversal/<slug>.idx`; the lane's `repairs.jsonl`; `pool-hold.json`'s `run` key beside its `tasks`.

Sorted (the plan's reading, a GUESS but where a reader is named, each tested by step 2's walk, D10): LIVE - make's `F=`/`T=`
arguments, `pool-hold.json` (holds and run list), each `queue.txt`, `repairs.jsonl`, `lane.jsonl` (read by `lane_log`,
`builder_queue/policy/kept.rs`, `builder_queue/repairs.rs`, `lane_wake`), `findings.jsonl` (its `deferred` lines name `<feature>
T<n>`, read by `task_add/carried.rs` and `tier_review.rs`), a feature's `arbiter.jsonl` and `gm-review.jsonl` (D7), `builder-pool.json`, the task branches and the done and base refs, trigger ids and plan
triggers, `arbiter-ruled.jsonl` and `dropped-dispatches.jsonl`, the `l7r-cache` ranking, and the event logs while a task is in
flight. HISTORY, needing no map (the spec's last edge case) - citations of tasks in code, docs and other specs, `l7r-reports`,
`l7r-lane/agents`, `l7r-lane/reviews`, `l7r-handoffs`, `l7r-close-out`, `l7r-process-format`, the memory samples and
`watchdog.jsonl`.

## Decisions

**D1 - the order.** Step 1, the cap (smallest, first), then step 2, the move tool, the map and the readers, then step 3, the
moves by the session's procedure (D11). A consequence: once step 1 lands, 477 (600+ tasks) and 485 (179) refuse every filing, so
their successors are recorded first (D3), and a finding meant for either is filed in 489 or 490, where it counts toward the fill
(FR-011) like any task. The filers that cannot choose (the lane's carry, `rust/gate/crates/lane/src/review/carry.rs`, through
`task_add::cli_wrote_by`; a builder's follow-up, `scripts/container/builder/common.md`): on a refusal that names successors, the
carry files into the last one on the `**Successors**:` line whose spec is not Closed, and the builder's brief says to do the same
(the plan's choice); on one that names none, the carry keeps its finding deferred and says so, as on any refusal today.

**D2 - the count and the cap (FR-001, FR-003, FR-010).** The count is the number of distinct ids in the text `next_id` gathers
(D1's Technical Context) plus the shared reservation's ids for the feature, less the ids the map (D5) records as moved out of it.
A box in two part files is one id (485's stale parts). One constant, `TASK_CAP = 100`, in the shared crate, read by `make task-add`
and `make task-move` (FR-012). A filing is refused, nothing written, when the count is `TASK_CAP - 1` or more (its 100th task), or
when the spec's Status closes the feature (`speckit::closed_text`), whatever the count: `closed.rs`'s say becomes a refusal,
reversing 470 T153's "said, not refused" (FR-010).

**D3 - the successors are recorded in the closing feature's spec (FR-002).** A `**Successors**:` line in its `spec.md`, the feature
numbers in order. A spec line is written by a spec amendment, never by a tool or the session (`coordinator_hooks.rs`): one
amendment each for 477 (489) and 485 (490) before step 1 lands; the closing amendments (D11) add the further successors the move
claimed. `make task-add`'s refusal names that line's features (US1 scenario 1); with none, the two routes as FR-013 ranks them -
closing and moving the preferred one, filing a new feature and leaving the old one where every open task is in flight or on the
run list - and that a successor is claimed first, by `make claim` (US1 scenario 2). The refusal builds no exception route: which
route applies is the session's call (FR-013).

**D4 - a moved task is renumbered (the spec leaves it to the plan).** It takes the successor's next id from `next_id`, reserved
under the filing lock as a filing's is, as the hand moves of 475 and 477 did. Keeping the number was weighed: 477's open ids run to
T644, so a successor's own ids would jump past them, and the section's digest changes either way (D6, D7). The line keeps its text,
its old reference first, `(moved from 477 T241)`; its plan section moves with its headings renumbered.

**D5 - the map: `specs/task-map.tsv`, outside every feature directory (FR-004, FR-008).** One line a moved task, tab-separated: the
old reference, the new, the date (`477 T241	489 T07	2026-12-16`). Committed, so every tree holds it; `feature_dirs` passes over a
file (Technical Context). One reader, `l7r_shared::speckit::moved::resolve(root, feature, task)`, read once a process, follows the
map until no line names the reference, so a task moved twice resolves through both moves (the spec's edge case); the move refuses
to write a line that would close a loop. The successors a refusal names come from D3, not the map. Observed passing over a file:
`speckit::feature_dirs` and `checks/arbiter.rs`'s `spec_dirs` (both keep directories only); the other walks (`gm_review/listing.rs`,
`spec_reads.rs`) and the spec-commit hook's path reading are tested on the file by unit 2b, the file moved out of `specs/` where one
fails.

**D6 - references inside moved material are rewritten at the move (the spec leaves how to the plan).** Each bare `T<n>` in a
moved task line, plan section or queue entry is qualified: to its new reference where `T<n>` moved, whichever successor took it;
to `477 T<n>` (or `485 T<n>`) where it did not; and in a line or section that itself came into the closing feature by an earlier
move (its old reference first, `(470 T86)`), to that origin feature, as 477's FR-002 read a bare reference there (no open 477 task
is such, observed 2026-12-16 by grep of its open boxes and plan parts). A qualified reference is left as it is; a decision id
(`T621-D1`) is renumbered by D7, not here. So a bare reference never reads as the successor's own task of that number, and
nothing has to know where the text came from. `waits=` takes a qualified `<feature>:T<n>` beside the bare form (the queue's format
line and its parser in `builder_queue/`). A wait on a task left behind done is dropped at the move, the drop said in the entry's
`note=` (`waits on 477 T569 dropped: done at the move`), so no reader opens the closed directory to find it done (FR-008).

**D7 - a review moves with its task (FR-006).** For each moved task the successor's `plan-review.json` receives its record: where the
record's `section_sha256` matched the old section at the move, under the new section's digest, its decisions' ids renumbered
(`T621-D1` to `T07-D1`) and a `moved_from` field naming the old reference and digest; where it did not match, under its old
digest, so a stale review stays stale and owes the review it owed. A block review is carried the same way under its renumbered
heading. The plan gate's reading is not changed: it finds a record whose digest matches, as for any task. The tool writes the
record, as `make task-move`, not as the reviewer: unit 2c checks that no guard or commit hook refuses that write (FOR REVIEW).
An open task's lines of the feature's `arbiter.jsonl` and `gm-review.jsonl` (rulings and reviews that still bind it) are copied
into the successor's files, their references rewritten as D6, the old lines kept as history (FR-008: no live reader opens the
closed file for them).

**D8 - which open tasks go to which successor (the spec leaves it to the plan).** In the order the lane would take them: the run
list's, then the queue's, then the boxes' order in tasks.md, the parts its index lists, and then every other part file under its
`tasks/`, unlisted or stale (485's three), in name order. The move carries every open box it finds in the closing feature (FR-004
and FR-007 set no listed-parts limit; the plan review's ruling of 2026-12-16 and the session's settlement of it). A box standing
twice - the same id and the same text - is carried once, its listed copy the one carried (the spec's edge case). A box the move
cannot place is refused by name (its file, line and id), the move writing nothing, never passed over; the plan reads as such a
box (the plan's reading): two open boxes of one id whose text differs, and an open box in an unlisted part whose id is ticked or
archived elsewhere in the feature (485 T177's stale T57). The session clears what is named - 485 T179's removal of the stale parts
among it - and runs the move again. Each successor is filled to `min(TASK_FILL, TASK_CAP - 1)` by D2's count, its own tasks among them;
`TASK_FILL = 50` is the spec's GUESS, one constant beside `TASK_CAP` (FR-011, FR-012). A queue entry naming several tasks moves
whole into one successor, so a successor may stop short of the fill by that entry's size (the plan's choice: the entry is one
handout). The GM review box (`- [ ] GM review`) is no task and stays in the closed feature, as 468's and 470's did (477 spec
FR-004).

**D9 - a further successor is claimed at the move; its spec comes after its tasks (the spec leaves it to the plan).** The move runs
`make claim SLUG=<the first successor's slug>-<n>` (489's further ones `lane-builder-followups-3`, `-4`; 490's
`task-procedures-by-kind-3`), copies the first successor's `request.md` into it, as 490's is a copy of 489's, and writes its
tasks.md, plan.md, plan-review.json and queue.txt. Its number is known only at the move, so its spec is a spec-cycle dispatch after
it, and its tasks stay held until that spec is FAITHFUL (D11). A feature directory with request.md alone is read today without
error (490's, observed 2026-12-16).

**D10 - the readers (FR-005, FR-008).** Two halves. (a) The state the move can rewrite, it rewrites: `pool-hold.json`'s holds and
run list, each `queue.txt` (the entry moved into the successor's), `repairs.jsonl`'s owed repairs, and `builder-pool.json`'s
entries (none at the move under D11). (b) A reference that arrives from outside that state - make's arguments, a task branch, a
done or base ref, a trigger id, a plan trigger, an arbiter or GM-review record, a citation - is resolved by `moved::resolve` where
its `(feature, task)` pair is parsed, before any directory is looked up. Step 2's first unit walks FR-008's starting points
outward through their callers and records the list in its plan section: `speckit::feature_dirs`, `feature`, `features` and
`builder_queue/policy/spec_reads.rs`'s `dir_of`; the other functions found turning a feature into its directory -
`checks/arbiter.rs`'s `spec_dirs` and `feature_dir`, `builder_stop_hooks.rs`'s `spec_dir`, `stale_terms.rs`'s and
`ledger_passes/left/whose.rs`'s `feature_dir`, `gm_review/listing.rs`'s `spec_dirs`; `builder_tree::feature_key` (13 files call
it; observed 2026-12-16, method: `grep -rl feature_key` over rust/**/*.rs); and `task_refs.rs`'s branch and ref names. An event log is read under every reference of the task's chain (the old slug's log
and the new), so a task in flight across the move keeps its claims (US2 scenario 4). SC-003's scratch clone, both closed
directories removed, is the test that the list is whole.

**D11 - the session's procedure for the moves (step 3; request.md, "2026-12-16: moving the open tasks while they are being
worked").** The GM, 2026-12-16, on the tasks filed since and the move while they are worked: "those new filed tasks are going to end
up moving into that new feature that we file once that happens, right?", and "presumably, you will do something sensible, like even
if it involves not assigning new tasks to builders until you are able to close out the feature so that it doesn't lag forever". The
session answered with five steps - hold every open task of the closing feature, let in-flight builders and repairs hand in under the
old numbers, run the move once when no one holds a tree, resume from the successors, close the old feature - and the section's note
records his reply, "Okay, that sounds good". Those five are (b) to (f) below; (a), the unlanded-hand-in condition in (d), the
start-base condition in (e) and the FAITHFUL gate on a further successor are the plan's own, not his or the accepted answer's.
(a) The `**Successors**:` amendments (D3), before step 1 lands. (b) Every open task of the closing feature held,
`make pool-hold TASKS="477 T<n> ..." REASON="489 move"`; a task's own earlier hold stays as it was and is carried by the move as
its hold (FR-004), apart from these. His "new filed tasks": one filed in the closing feature before step 1 lands is an open box at
the hold and moves with the rest at (d); from step 1 on, none can be filed there (D1), so the hold leaves no new task of it to
reach a builder. (c) In-flight builders and lane repairs hand in under the old numbers and land and tick in the
old feature as now. (d) When no pool tree holds a task of the closing feature and no hand-in of one is unlanded (a done ref or task
branch not yet carried, as `make land F=477 485 T=477:T611 ...` was carrying on 2026-12-16), the move runs once (`make task-move F=477 TO=489`,
then `F=485 TO=490`), its changes committed and filed by `make file-staged`. (e) Resume, once the move's commit is on the builders' start base (staging promoted to
`develop`: until then a tree started for a moved task holds no map and no moved box, while `pool-hold.json` and `repairs.jsonl`
changed at the move): the holds with the move's reason lifted on the new references, every other hold kept; a further successor's tasks lifted once its spec is FAITHFUL (D9). (f) The closing
amendments: 477's and 485's Status Closed, naming every successor the move claimed (US3 scenario 3). The resolver (D10) still
serves any hand-in that lands between (c) and (d) under an old reference (US2 scenario 4).

**D12 - an old box in the closed feature.** The move ticks it in the withdrawn form `speckit::withdrawn_box` reads, `Withdrawn
<date>: moved to 489 T07`, the task's line otherwise kept, and every copy of a box D8 carried once is ticked the same way (the
plan's choice: no open copy is left in a stale part), as 477 FR-003 did by hand; its plan section and review record stay in
the closed directory as history. `make task-withdraw` is not called: it refuses a filled or reviewed section.

**D13 - request.md slicing for review and arbiter bundles is not planned.** The spec withdrew it in round 1 (FR-009, SC-004: "not
the GM's ask; the question is RN-199's") and lists it Out of Scope; the request holds no words for it. It needs his words and a spec
amendment first.

## The steps, as units for `make task-add`

1. **The cap** (D2, D3): `task_add/cap.rs`, `TASK_CAP` in the shared crate, the Closed refusal in `closed.rs`, the `**Successors**:`
   reader; SC-001. Before it lands: D11 (a).
2. **The move tool and the readers** (D4 to D10, D12): (2a) the reader walk recorded (D10); (2b) `speckit/moved.rs`, the map's
   reader, and `waits=`'s qualified form; (2c) `make task-move`, its fill, claims and rewrites, its carry from every part file (unlisted ones among them, a
   duplicate once) and its by-name refusal of a box it cannot place (D8), red-green on SC-002 and SC-005;
   (2d) the readers of (2a) moved onto the resolver.
3. **The moves** (D11): run by the session, SC-003 checked on them.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 1 item (Summary credits GM too much), applied.
- 2026-12-16, round 2: CHANGES REQUIRED, 1 item (Summary quote moved to D11), applied.
- 2026-12-16, round 3: FAITHFUL.
- 2026-12-16, round 1: FAITHFUL.
