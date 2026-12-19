# 494-lane-builder-followups-5 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-18 -->
### T27 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T27 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-18 -->
### T39 (494 T16 found one import cycle through most of l7r_shared, which no crate boundary can part)

- **Approach**: the items the cycle hangs on move to lower modules and every caller names them there. No behavior changes.
  - New modules under `rust/guard/shared/src`: `names.rs` (the logs', the queue's and the lane's file names, the refs, the tag),
    `kept_file.rs` (a log's lines kept by its growth), `repair_type.rs` (the `Repair` type with its methods), `task_refs.rs` and
    `soft_cap.rs` (moved whole).
  - Into modules that stand: `iso` (`now`, `epoch`, `utc`), `pyjson` (`falsy`, `py_text`), `py_text` (`py_lines`, `is_task`),
    `layout` (`common_git_dir`, `log_path`, `log_path_in`), `env` (`count`).
  - The largest cycle fell from 27 modules and 89,342 lines to 3 modules and 27,197 lines, measured 2026-12-18 (method: the record's
    `graph.py`, before and after).
  - The five pieces show no cycle with `MOVES` emptied, measured 2026-12-18 (method: the record's `split.py <dir> moved`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| items moved down | n/a: tooling, no map drawn | n/a | none | n/a |

### T39 Approach (checklist part A)

1. **The goal, in the world.** l7r_shared can be cut into crates, so several builders compile at once without one compile crowding
   the others out of memory.
2. **The constraints.** The task line: the items 494 T16 names, moved inside the crate, no behavior changed.
3. **Where each comes from.** O: 494 T16's record, `docs/records/measurements/2026-12-18/494-t16-shared-guard-split/results.md`.
4. **Do they describe the world here?** The graph was read again on this tree before any edit: the same 27 modules, measured
   2026-12-18 (method: `graph.py`).
5. **The order.** After T16, before T40, which makes the crates.
6. **The exits.** Green: `split.py` prints no cycle for the five pieces with `MOVES` emptied, and the crates' tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `split-after-t39.txt` beside the record.
10. **Before moving a constant.** Each keeps its value. Only its module and, for five, its name change.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect's fix: it clears what bars T40's split.

**Decisions**
- A moved item is not re-exported from its old module, so a later crate names the piece it uses (T16's finding 5). The exception is
  `builder_queue::repairs`, which re-exports the `Repair` type and its words: whoever reads them there uses the queue already.
- `lane_log::kept` keeps a short `lines_kept` over `kept_file::text_kept`, since it asks the lane's tail reader first.
- `builder_pool::cap` takes the recorded count from its caller, as T16 proposed, so the pool no longer reads the tiers above it.
- `epoch` uses `iso`'s own calendar helpers in place of the arbiter's second copy of them. Its tests are unchanged.
- `common_git_dir` asks whether the `.git` file names a directory without the event log's pattern. A new test in
  `rust/guard/shared/src/layout/tests.rs` pins its answers.
- `task_refs` and `wait_for` are placed in the lane piece, where T16 had the base and the queue: the lane's modules read both, and
  both read the lane's. `split.py`'s `moved` option says so, and its output without the option is unchanged.

**Found and left?** none

**Performance work?** Yes, the builders' loop, not the engine: it makes T40's split possible. Nothing is faster by this task alone, and
no engine stage is timed.

**Decided by a measurement?** No. The figures confirm the task's own done condition. They are in T16's record, which
`docs/process/audits/declined-rust-compile-levers.md` names.

<!-- plan-archive: archived 2026-12-18 -->
### T35 (the GM found two halves of a crate still too large)

- **Approach**: `l7r_gate_lane` is cut into seven crates and `l7r_gate_measure` into three, by their module graphs, files moved and
  not rewritten, measured 2026-12-18 (P). Record: `docs/records/measurements/2026-12-18/494-t35-lane-measure-split/results.md` (P below).
  - **The lane's seam.** Its 106 files were one import cycle, closed by constants and small helpers, measured 2026-12-18 (P). Those move into `lane_base`
    (the log, the locks, a hold, a batch's lines, a red's attribution). Above it stand `lane_dispatch`, then `lane_watch` and
    `lane_tier`, then `lane_batch`, then `lane_runner`, then `lane` (the command line, the status segment, the hold, the flow test).
  - **measure's seam.** Its modules were nearly all independent: `measure_lane` (the lane's and the pool's reports), `measure_session`
    (the sessions' and the reviews'), and `measure` with the rest and the command line, re-exporting both as it does `measure_time`.
  - **No facade for the lane.** Each crate names the pieces it uses, and the binary names three of them. No generic crosses a boundary.
  - **Memory.** The largest test build peaks at 0.59 GB against 1.20, and measure's at 0.38 against 0.64, measured 2026-12-18 (P).
  - **An edit.** After an edit of the batch step its test build peaks at 0.54 GB against 0.87, measured 2026-12-18 (P).
  - **Rebuilds.** A commit recompiles 51.9k lines of these crates on average against 83.5k, over 436 commits, measured 2026-12-18 (P).
  - **What does not move.** The `l7r_gate` binary peaks at 0.69 GB before and after, measured 2026-12-18 (P).
- **The one behavior the cut would have changed, and its fix.** Three places asked `cfg(test)` whether they ran under a test: the
  supervisor's program, the logs kept parsed, and the program a dispatch starts. That holds only in the crate under test. Once split,
  a test in `lane` calling the runner's library took the test harness for the supervisor, and a dispatch in one would have started
  the real `claude` (468 T158's defect). `lane_base/src/gate.rs` now answers at run time: `exe()` is this process's own `l7r-gate`,
  by its file name, and none in any other program. The binary's own answers are unchanged.
- **Red first**: on the split without `gate.rs`, `lane` 141 passed and 5 failed, each start holding no lock in its wait, and with it 146
  passed and 0 failed, measured 2026-12-18 (`make rust-test`). `lane_base` 55 passed and 1 failed, a child test named by its old path,
  then 57 and 0, measured 2026-12-18 (`make rust-test`).
- **Tests reshaped**, since a lower crate cannot call a higher one. No test is dropped without its replacement:
  - Two batch tests that asked `make lane status` or the wake now assert the batch's state, and the other half is a new test in
    `lane_watch` (a batch awaiting its review is neither dead nor stalled) and in `lane` (status reads it as waiting).
  - The `tiers` and `eject` verbs' command-line halves are tests of `lane`, beside the functions' own in `lane_tier` and `lane_batch`.
  - `layout_world.rs`, copied in the lane and measure crates, is one file in `core`'s testkit with its own tests. `measure_time` and `reviews` keep their copies.
- **Process records in step.** Every path in the process decisions, the audits (their `command:` lines too), the guides and the
  comments names the new place, and each crate has its own `CLAUDE.md`. `dispatch/run.rs` cites
  `POOL_TREES_KEPT_BUSY.runner_dispatches` itself, since the citation moved away with `after_verb`. 13 tests of the tier's repair
  builder are listed `untested_by_design` there: they stood unstated before, and moving their file brought them into the check, observed 2026-12-18, method: check process-idents.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the split, and `gate.rs` | the binary's own answers, pinned by `gate/tests.rs` and the five starts above | n/a: tooling, no map drawn | none | n/a |

### T35 Approach (checklist part A)

1. **The goal, in the world.** Several builders compile at once without one compile crowding out the others, and an edit rebuilds
   only what stands on it.
2. **The constraints.** The task line: cut by dependency shape and not by lines, a small common crate, no generics on the new
   boundaries, and the figures before and after.
3. **Where each comes from.** G: the GM's words of 2026-12-17 in the task line. O: 494 T16's and 477 T703's records, and this one.
4. **Do they describe the world here?** Both sides were built at the tree's own profile with its own linker, not projected.
5. **The order.** The base first, then each crate above it, then `measure`, which nothing here reads.
6. **The exits.** Green: the first tier's checks and the review. Red: the split set down with its record, a claim that it cannot be done
   ruled through `make arbiter-ask`.
7. **The search smell.** None. The layers are the graph's own.
8. **The budget.** One landing.
9. **Done, measured.** The record's tables.
10. **Before moving a constant.** None changes value. Each moved one keeps its comment.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** `gate.rs` mends what the cut broke, and was red first.

**Limits accepted**
- `lane_batch` stays at 32.4k lines, measured 2026-12-18 (P). It is one module tree, moved whole, and a finer cut was not tried.
- An edit of `lane_base` rebuilds every lane crate for the binary, nine rustc runs, measured 2026-12-18 (P).
- The walls were taken beside other builders, at load 13 to 60, measured 2026-12-18 (P). The choice rests on the peaks and the graph.

**Found and left?** None.

**Performance work?** Yes, the builders' loop, not the engine: compile memory and what an edit recompiles. No engine stage is timed.

**Decided by a measurement?** Yes: the cut keeps what the figures above show. Recorded in
`docs/process/audits/declined-rust-compile-levers.md`, which names `docs/records/measurements/2026-12-18/494-t35-lane-measure-split/results.md`.

(P) `before.sh`, `before-redo.sh`, `after.sh` and `replay.py` beside the record, run 2026-12-18 17:43Z to 20:41Z.

<!-- plan-archive: archived 2026-12-19 -->
### T45 (two prompts stood in the hook's unbounded `git fetch` past its timeout)

- **Approach**: in `scripts/sync-with-main.sh` `sync_in`: (1) a prompt's run (`--background-render`) asks GitHub nothing, in any tree: it goes on with the `origin/main` at hand, which the push that moves main moves. The staged coordinator's tree takes `develop`'s tip, pulls stubs and refreshes the index as before; a coordinator's tree that takes main merges that ref; the mirror follows it in both. (2) The edit hook's run (`--hook`, before an edit in a clean tree behind its base; no prompt) asks nothing in the staged coordinator's tree, and in a tree that takes main asks once, cut by `timeout` at `SYNC_FETCH_SECS` (10 s, a GUESS knob), then goes on with the ref it has and says so in one line. No hook's mirror refresh or merge asks GitHub again: the old path asked up to three times (fetch, mirror, pull). (3) A run by hand is unchanged. (4) `sync-with-main.sh mirror`, the correctness tier's direct push's refresh, now starts the background render. (5) The guard's notices: "auto-synced <tree> with develop" in the staged coordinator's tree, and "mirror refreshed" without "from GitHub main".

**Where this goes past the task line.** The line keeps the fetch, bounded, for a session whose tree takes main. The first plan review (2026-12-18) found no reason in his words or in the table below for a prompt to fetch in any tree, so the bounded fetch stays on the edit hook alone.

**What leaned on the prompt's fetch** (read in the code, 2026-12-18):

| what | where it has it now |
|---|---|
| `/diagram`'s fast-forward | the push: `done` and `push` call `mirror_refresh`; the tier's direct, alone and filings pushes call `mirror` (`direct.rs`, `alone.rs`, `filings.rs`). A push here that ran neither is still taken at the next prompt, from the ref it moved |
| the background render | `done` starts it; `mirror` did not, and waited for the next prompt: fixed here. The prompt still starts the runner, so a FAILED render is retried |
| `refuse_unrelated_history` | `push` after its own fetch, and the landing's first pass (`parity.rs`); the prompt still asks it of the ref at hand |
| the mid-task mirror refresh | the same push; the prompt's `--mirror-only` follows the ref at hand |
| a push to GitHub from elsewhere | the landing's own fetch (`push_cmd`; the tier and the lane fetch `origin main` before they read it): case 48 |

### T45 Approach (checklist part A)

1. **The goal, in the world.** A message to the session is answered at once, whatever GitHub does.
2. **The constraints.** The staged coordinator's tree takes `develop` alone (477 T452); the mirror is fast-forward only and a hand commit in it is refused (feature 169); a skipped refresh is said (464 T106); the hook waits a bounded time (`SYNC_IN_LOCK_BOUNDED`).
3. **Where each comes from.** G: "Why are we doing a git fetch on a user prompt submit? That seems inefficient" (2026-12-19). O: one hook fetch of 59.2 s and one never ended, of 290 with a median of 0.26 s and no other past 10 s, measured 2026-12-19 (the task line's reading of `.sync-in.steps.log`). O: `origin/main`'s reflog, its newest 20 entries all `update by push`, measured 2026-12-18 (`git reflog show origin/main`).
4. **Do they describe the world here?** Red-first over a remote that hangs: 17 failures in cases 35 and 46 to 48 on the old script, measured 2026-12-18 (the suite run with `SYNC_CASES` on those four).
5. **The order.** Alone; after no other task.
6. **The exits.** Green: `tests/hooks/test-sync-with-main.sh` whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one cause, read from the steps log.
8. **The budget.** One landing.
9. **Done, measured.** Case 46: the stub that marks each ask of GitHub is never run by the staged coordinator's three hook forms. Case 47, a tree that takes main: its two prompt forms never ask either, its edit hook's fetch of a remote that hangs is cut at the setting, asked once and said in one line, and a hand run waits it out. No timing is claimed.
10. **Before moving a constant.** n/a: `SYNC_FETCH_SECS` is new, its value the task line's, labeled a GUESS.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A prompt is held for a minute and its hook then killed.

**A choice the task line did not dictate.** The edit hook's fetch that fails quickly (no network) also goes on with the refs at hand and says git's reason, where it stopped the sync before: it is the same GitHub not answering, and a stop would hold the tree on a stale base for it.

**Found and left?** none

**Performance work?** no: a bound on a wait and a call removed; no speed is claimed.

**Decided by a measurement?** no

