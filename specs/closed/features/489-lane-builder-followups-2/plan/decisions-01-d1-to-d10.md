<!-- Part 1 of specs/489-lane-builder-followups-2/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D1 - the order.** Step 1, the cap (smallest, first), then step 2, the move tool, the map and the readers, then step 3, the
moves by the session's procedure (D11). A consequence: once step 1 lands, 477 (600+ tasks) and 485 (179) refuse every filing, so
their successors are recorded first (D3), and a finding meant for either is filed in 489 or 490, where it counts toward the fill
(FR-011) like any task. The filers that cannot choose (the lane's carry, `rust/gate/crates/lane/src/review/carry.rs`, through
`task_add::cli_wrote_by`; a builder's follow-up, `scripts/container/builder/common.md`): on a refusal that names successors, the
carry files into the last one on the `**Successors**:` line whose spec is not Closed, and the builder's brief says to do the same
(the plan's choice); on one that names none, the carry keeps its finding deferred and says so, as on any refusal today.

**D2 - the count and the cap (FR-001, FR-003, FR-010).** The count is the number of distinct ids in the text `next_id` gathers
(D1's Technical Context) plus the shared reservation's ids for the feature, less the ids the map (D5) records as moved out of it.
A box in more than one part file is one id (485's stale parts). One constant, `TASK_CAP = 100`, in the shared crate, read by `make task-add`
and `make task-move` (FR-012). A filing is refused, nothing written, when the count is `TASK_CAP - 1` or more (its 100th task), or
when the spec's Status closes the feature (`speckit::closed_text`), whatever the count: `closed.rs`'s say becomes a refusal,
reversing 470 T153's "said, not refused" (FR-010).

**D3 - the successors are recorded in the closing feature's spec (FR-002).** A `**Successors**:` line in its `spec.md`, the feature
numbers in order. A spec line is written by a spec amendment, never by a tool or the session (`coordinator_hooks.rs`): one
amendment each for 477 (489) and 485 (490) before step 1 lands; the closing amendments (D11) add the further successors the move
claimed. `make task-add`'s refusal names that line's features (US1 scenario 1); with none, that a successor is
claimed first, by `make claim`, and recorded on that line (US1 scenario 2); at the cap the refusal for a feature whose Status is
not Closed says it stays open, takes no more tasks and closes when its own are done, and names no close-out route - a Closed
feature's refusal is FR-010's and does not say it stays open; a feature is closed and moved (US2) only where
the GM asks for it (FR-013).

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

