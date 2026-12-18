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

