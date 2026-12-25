<!-- Part of specs/486-one-writer-one-home/plan.md: decision D12, the writer inventory (spec SC-008) -->

**D12 - every writer the spec's searches found, with its outcome and test.** Each search was run as the spec gives it, tests and
fixtures left out, at the commit it names (2026-12-13); each hit was read with its enclosing function (`git grep -n -p`), and a
call whose ref was unclear was read in its file. No file the searches name has changed since e935ac6d06 (`git diff --stat
e935ac6d06 HEAD` over the crates, empty, 2026-12-13). "Kept" is a writer this phase leaves on its route, because that route is the
hand-in, the filing, or one of the moves themselves (the promotion's fast-forward or merge, the landing's merge, an ejection's
revert). The test column names the flow case (US3 scenario n, D1) or the task's own test.

### US1 scenario 3's search (ticks), at e935ac6d06: 37 files

| file (under `rust/gate/crates/` unless named) | what it writes | outcome | task, test |
|---|---|---|---|
| `lane/src/snapshot/promoted.rs` | the promotion's ticks on `develop`, its `owed` tick line | gone | T06, case 2 |
| `lane/src/snapshot/direct.rs` (`tick_held`, `ticked_on_develop`) | the direct route's ticks on main; the promotion's tick commit onto `develop` | gone (D3); the push of `develop`'s tip kept | T06, case 2 and its own test |
| `lane/src/runner/run/other_route.rs` | ticks on main of a hand-in main reached by another route | gone (D3) | T06, its tests deleted with it |
| `lane/src/runner/run/owed_tick.rs` | ticks on main of a task owed its tick | gone (D3); earlier hand-ins ticked by T13 | T06, T13 |
| `land/src/land/ticks.rs`, `land/src/land.rs` (its tick revert) | `make land`'s ticks onto main | gone (D3) | T07, case 3 |
| `land/src/land/snapshot_box.rs` | none: a reader; its owed-tick note | note gone, reader kept | T07 |
| `land/src/land/hand_in/already_built.rs` | an ALREADY_BUILT withdrawal's tick, filed onto `staging` | kept: already the filing route | T07 re-runs its tests |
| `task/src/tick.rs`, `task/src/lib.rs` | the tick itself | kept; called by the hand-in (T05) and `make tick`'s filing (T03) | T03, T05, case 1 |
| `arbiter/src/arbiter/fixes.rs`, `commands.rs`, `arbiter.rs`, `arbiter/CLAUDE.md` | a fix pended or settled for a landing (`--landing`, `LANDING=`) | tracked rows (D8) | T11, SC-009's test |
| `land/src/land/cheap.rs`, `groups.rs`, `inproc.rs`, `parity.rs`, `claims_wait.rs` | none: the first pass reads `L7R_LAND_TICKS` for its tick checks and holding box | the tick checks under `L7R_LANE_BATCH` go; the task list kept for the ledger and claims readers | T07 |
| `cohort/src/speckit_todo.rs`, `owed/src/record/triage.rs`, `reviews/src/reviews/ledger_passes.rs`, `ledger_passes/left.rs`, `left/hand_in.rs`, `left/lane.rs`, `reviews/owed.rs`, `owed/cli.rs`, `owed/discharged.rs` | none: readers of which tasks a landing names | kept; `left.rs`'s rule read again when the rows move to the hand-in | T09 |
| `rust/guard/shared/src/builder_queue/policy/on_main.rs`, `env.rs`, `speckit.rs`; `rust/guard/src/guards/scratch_sweep_hooks/sweep/leftovers.rs` | none: the owed-tick list, env names, the holding box, a sweep's mention | kept; the owed list read by T13 | T13 |
| `scripts/gates/review-gate.sh`, `scripts/sync-with-main.sh`, `Makefile` | none: pass `L7R_LAND_TICKS` on; `make tick`'s and `make land`'s help | kept; `make tick`'s help says it files onto `staging` | T03, T07 |
| `land/CLAUDE.md`, `lane/CLAUDE.md` | none: the crates' rows | rows rewritten by the task changing each module | T06, T07 |

### US2 scenario 3's search (commits onto a branch), at e935ac6d06: 96 files

Writers onto `staging`, `develop` or main that are the landing's own, each given its route:

| file | what it writes onto main today | outcome (D7) | task, test |
|---|---|---|---|
| `land/src/land/cheap.rs` (`write_ledger`) | the landed tasks' plan-review rows and traced passes | written by each task's hand-in; the landing checks them | T09, case 3 |
| `land/src/land/cheap.rs` (`records_on_the_way`) | the make-targets page; each moved ident's `refs.json`; the claims' moved rows | each at the hand-in or filing that moves its input (compared by the `make-docs` check, `check process-idents`' `names`, the claims gate's keys) | T10, case 3 |
| `land/src/land/long_runs.rs` (`commit_regenerated`) | what the gate regenerated under `pool/` | regenerated at landing, its commit filed onto `staging` (no check compares it) | T10 |
| `land/src/land/writers.rs` | the landing's commit helper (`record_commit`) | goes with its callers | T10 |
| `land/src/land/ticks.rs` | the ticks | gone (above) | T07 |
| `land/src/land/closing_report.rs` | the feature report at a closing tick | gone: written at the hand-in (D2) | T05 |
| `scripts/land-tooling.sh` | a tooling commit and its ledger rows, pushed onto main | kept: work by another route (US2 scenario 4), its rows in its commit | T09 |
| `scripts/sync-with-main.sh` (`push_cmd`; found by the ledger writers' grep, not the spec's) | the plan reviews' ledger rows, committed at every push | written by the hand-in or `make file-staged` instead; the push writes none (D7) | T09 |
| `lane/src/snapshot/direct.rs` | the tick commit on main | gone (above) | T06 |

Kept - the moves themselves: `land/src/land/branches.rs` (`staging` and `develop` moved by compare-and-swap); `eject_revert.rs`
(the revert, widened by T08, case 5); `take_main.rs` and `pull_archive.rs` (main merged into `staging`, case 4); `keep.rs` (a
repair's conflict-kept merge or revert); the lane's `runner/run/snapshot/red.rs` (main merged into the candidate),
`red/candidate.rs` (an ejected change reverted in the candidate), `red/hunks.rs` (a fix-up picked onto it).

Kept - the hand-in and the filing, the routes this phase uses: `land/src/land/hand_in.rs`, `hand_in/decisions.rs`,
`hand_in/integrate.rs`, `hand_in/staged.rs`, `hand_in/already_built.rs`, `carry/taken.rs`, `task/src/builder_done.rs` (the hand-in;
T05 adds the tick, case 1); `land/src/land/file_staged.rs`, `file_staged/rolled.rs`, `process_refs.rs` (the filing);
`task/src/task_add/released.rs` (a filing committed in a released pool tree, carried by its hand-in); `lane/src/review/own.rs` and
`reviews/src/reviews/ledger_passes/own_commit.rs` (rows or filings committed on the tree's own HEAD, then filed);
`land/src/land/carry/pull_stubs.rs` (stale stubs taken out after a pull of main, committed on the clone's HEAD, filed next).

Kept - work, not state: `land/src/land/hand_in/fixup.rs`, `hand_in/fixup/ended.rs` and the lane's `runner/run/fixup/head.rs` (a
batch's fix-up and lint head start, on the batch's ref); `lane/src/runner/run/spec_taken.rs` (the candidate takes `staging`'s own
`tasks.md` and archive, adding none of its own).

No branch written - private refs alone (`update-ref` under `refs/l7r/`, a batch's or a done ref): `land/src/land/carry.rs`,
`folded.rs`, `file_staged/kept_ref.rs`; the lane's `end.rs`, `end/carry.rs`, `runner/run.rs`, `runner/run/fixup.rs`,
`fixup/late.rs`, `runner/run/landed.rs`, `runner/run/snapshot.rs`, `snapshot/out.rs`; the task crate's `builder_done/answered.rs`,
`builder_tree/base.rs`, `builder_tree/pin.rs`, `builder_tree/task_branch.rs`, `builder_tree/layout/cutover/restore.rs`.

No git write - a JSON field named `commit`, an operation's name, doc text, or a test helper inside the file (`file_staged/done_rows.rs`,
`file_staged/sections.rs`, `inproc.rs`): the cohort crate's `cohort.rs`, `cohort/known.rs`, `cohort/seeds.rs`; the land crate's
`backup.rs`, `carry/ledger.rs`, `carry/overlap.rs`, `ended_fixup.rs`, `hand_in/fixup/later.rs`, `unfinished.rs`; the lane crate's
`dispatch/builder.rs`, `dispatch/reap.rs`, `log.rs`, `moot.rs`, `moot/carried.rs`, `review.rs`, `review/carry.rs`,
`runner/built.rs`, `runner/run/fixup/fold.rs`, `runner/run/owed_tick.rs` (its tick is the first table's), `snapshot/alone.rs`,
`snapshot/pending.rs`, `runner/run/snapshot/review.rs`, `snapshot/spent.rs`, `segment.rs`, `snapshot/red/hand_ins.rs`,
`snapshot/review.rs`, `snapshot/waits.rs`; the reviews crate's `closing/landing.rs` (its fix settling is the next search's),
`owed/deferred.rs`, `prereq/tree.rs`, `snapshot.rs`, `tier_review.rs`; the task crate's `builder_brief/built.rs`,
`builder_done/build_on.rs`, `builder_done/pool_log.rs`, `builder_done/whole.rs`, `builder_done/withdrawn.rs`, `builder_tree.rs`,
`builder_tree/layout/park.rs`, `builder_tree/pushed.rs`, `builder_tree/settled.rs`, `tick/late.rs`, `tick/refusal.rs`.

### US2 scenario 5's search (a fix's state), at 57b0d5f446: 22 files

| file | role | outcome (D8) | task, test |
|---|---|---|---|
| `arbiter/src/arbiter/fixes.rs` (`pend_fix`, `pend_at_hand_in`, `settle_fix`, `open_fixes`) | writes the done row; keeps the pending entry in the git directory; reads open fixes | the pending row and the done row tracked; the git-directory entry retired (T11); `open_fixes` reads the rows of the tree it is given (T16) | T11, T16, SC-009's test |
| `arbiter/src/arbiter.rs`, `arbiter/commands.rs` | `make arbiter-fix-done`, `LANDING=` | `LANDING=` writes the pending row, filed onto `staging` | T11 |
| `reviews/src/reviews/closing/landing.rs`, `reviews/closing.rs` | settles a pending fix in the landing's tick; the fix hold at landing | settles nothing at landing; the hold read at the hand-in | T16 |
| `land/src/land/hand_in.rs`, `task/src/builder_done/whole.rs` | pends a fix at hand-in (`ARBITER_FIX=`) | writes the row into the hand-in's commit | T11 |
| `task/src/tick.rs`, `task/src/tick/refusal.rs` | the tick's fix check and its settling | run at the hand-in (D2) over the tracked rows | T05, T11, T16 |
| `land/src/land/eject_revert.rs`, `lane/src/runner/run/eject.rs` | the untick's done-row removal | the ejected hand-in's own row taken out (D4) | T08, T16 |
| `lane/src/attribute.rs`, `lane/src/snapshot/red.rs` | read a fix's hold at the first pass | read the rows at `develop`'s snapshot; the first pass's tick hold gone (D3) | T07, T16 |
| `author/src/claim.rs`, `cohort/src/cohort/known.rs`, `measure/src/measure/pre_review.rs`, `reviews/src/reviews/gm_review/listing.rs`, `task/src/builder_brief.rs`, `builder_brief/arbiter.rs`, `builder_brief/checks_line.rs`, `builder_brief/procedure.rs`, `task/src/task_add/procedure.rs` | read open fixes or a JSON `"fix"` key | kept: each reads the tracked rows, which hold done and pending after T11 | T16 re-runs their tests |
