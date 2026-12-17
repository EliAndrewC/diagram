# 489-lane-builder-followups-2 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-17 -->
### T09 (a correctness-tier repair handed in as `main r<n>` never lifted the tier's wait: r603, 2026-12-17 15:57-19:2xZ)

- **Approach**: the reader is mended, not the hand-in's keying. `snapshot/waits.rs`'s `answered` and `repaired` found a
  dependency's repair only as a later hand-in SHARING A TASK with the dependency's own hand-in (`HandIn::shares`). A tier
  repair is handed in as `make builder-done T=r<n> F=main`: its `done` line is `"detail": "main r<n>"`, `"repair_of": "r<n>"`,
  no `handed_in`, so it owns no task and is no hand-in to `log::hand_ins` at all; and where the ejected change was itself such
  a repair (f9f6f87844, `main r602`), no hand-in of it is found, so `answered` returned false at once. The one new reader,
  `later`, yields both: the hand-ins sharing a task of the dependency's hand-in, and every `done` line whose `repair_of` is the
  repair the dependency's `eject` line names (`repair_of`, the module's own reader), none the dependency itself, none ejected.
  `answered` (the wait) and `repaired` (the bisection's repair applied to a prefix, 470 T63) both read it, so a prefix between
  the dependent and such a repair runs with it too. Measured 2026-12-17 from the logs by hand: pool log line 19593 (`done`,
  `main r603`, c8101e5a3f, `repair_of` r603), lane.jsonl 31960 (`eject` f9f6f87844, `repair` r603) and 31974 (`waits` 4190836ae6
  on f9f6f87844, `repair` r603), the f9f6f87844 `done` line 19556 keyed `main r602` with no `handed_in`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| `later` in `answered` and `repaired` | the r603 replay test, red 1 of 14 on the old reader | new | none | `make repair-moot R=r<n>` by hand, as before |

### T09 Approach (checklist part A)

1. **The goal, in the world.** A dependent the correctness tier holds short of an ejected change runs once that change's
   repair is on `staging`, however the repair was keyed: by its tasks (`77 T58`) or as a tier repair (`main r603`).
2. **The constraints.** 470 T36 (the wait), 470 T63 (a prefix runs with the repair), lane-97's f148 (an ejected repair answers
   nothing), 470 T64 (a moot by change). Each kept: `later` drops an ejected commit, the moots are read first as before.
3. **Where each comes from.** O: the lane's and pool's logs above (the 3.4 h stall, observed 2026-12-17, method: the task line's reading of lane.jsonl by hand), the module's
   own doc for T36, T63, T64 and f148.
4. **Do they describe the world here?** Yes: the test `a_tier_repair_handed_in_keyed_main_r_n_answers_the_wait_on_the_change_it_repairs`
   (`snapshot/tests/waits.rs`) replays r603's keying through the tier's real step - the ejected change handed in as `main r0`
   with `repair_of` r0, ejected as r1, a dependent built on it waiting, the repair handed in as `main r1` with `repair_of` r1.
   On the old reader 13 passed, 1 failed, measured 2026-12-17 (make rust-test ONLY=snapshot::tests::waits, the wait never
   lifting, so another change's red was never reached: `left: [x]`, `right: [x, other]`), and after 14 passed, measured
   2026-12-17 (the same run, the prefix through the dependent run green with the repair applied, `repaired: [r]`).
5. **The order.** None asked: no task waits on it.
6. **The exits.** Green: the replay test and the waits module's other 13 green, `make builder-checks CRATE="rust/gate/crates/lane"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The replay test green; the lane's next tier repair keyed `main r<n>` lifts its wait at the next step.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: the tier ran the same cut through 7 starts with no snapshot for 3.4 h while r603's fix
    stood on `staging` (observed 2026-12-17, method: the task line's reading of lane.jsonl by hand), and after, `develop` moves at the first step after such a repair is handed in.

**Decisions** (the task line did not dictate them):

- The task line names one route ("the hand-in of a tier repair records it under the batch that filed it (check-<n> r<n>) and
  the tier reads it"); this task mends the reader instead. Why: the repair's `done` line already names it (`repair_of` r603),
  and the `eject` line the wait already reads names the same repair (`repair` r603), so the link is there without a new key;
  re-keying the hand-in would change what `make builder-done`, the tick, the moots and `repairs::open` read of every tier
  repair, for no fact the logs lack. A repair answered on either path (shared task, or `repair_of`) lifts the wait.
- A `done` line answering the repair counts whether or not it says `handed_in`: an integrate repair's (465 T04) is read the
  same way by `answered_on_main`; it still must be on the snapshot's tip and not on the revert, and not ejected.
- THE FLOW TEST (486 T17): this changes the tier's wait before a promotion, so a flow case is owed. The flow world hands in
  only as 900 T01 and its ejection files a task's repair; a tier repair keyed `main r<n>` needs an ejected change that is itself
  such a repair and a pool tree held as `main r<n>`, which the world lacks. The tier's own step (`snapshot::step`, through
  `direct::stepped`) runs the replay test here. Not fixed here: the flow world has no tier-repair hand-in to build on. Filed as T12; lands before T07.

**Found and left?**

- The flow test's case for a tier repair's hand-in lifting a wait (above). Not fixed here: the flow world has no tier-repair hand-in to build on. Filed as T12; lands before T07.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-17 -->
### T02 (489 plan step 1, the cap: D2, D3; US1, FR-001 to FR-003, FR-010, FR-013; SC-001)

- **Approach**: `make task-add` refuses, under the filing lock and before anything is written, a feature's `TASK_CAP`-th task and
  any task in a Closed feature, naming where it goes. `l7r_shared::speckit` gains `TASK_CAP = 100` (the one setting, FR-003;
  `PROCESS: GUESS` until RN-199 rules) and `successors(text)`, the spec's `**Successors**:` line read in order (D3). The task
  crate's `task_add/id.rs` splits `next_id`'s read into `held` (the ids as written and the reserved ones) and adds `count` - the
  distinct ids of every file and ref `next_id` reads plus the shared reservation's (D2: a box in two files is one id, open, done
  and withdrawn alike; observed 2026-12-17, method: the code read). `task_add/cap.rs` asks it: a count of `cap - 1` or more refuses (98 files its 99th, 99 is refused its
  100th; measured 2026-12-17 (`task_add/tests/cap.rs`)). `task_add/closed.rs`'s 470 T153 note ("said, not refused") becomes the Closed refusal, whatever the count (FR-010),
  and `elsewhere` names the successors and the command filing into the last one whose spec is not Closed (D1); with none named,
  one claimed first (`make claim`) and recorded by a spec amendment, and at the cap the GM's two routes, the close-and-move
  preferred, the leave-open one with its condition (FR-013). Red-first 2026-12-17 on the old code (`make rust-test
  CRATE=rust/gate/crates/task ONLY="task_add::tests::cap task_add::tests::closed"`): 5 failed, 1 passed (the 98-task filing,
  filed as before); green on the new: 75 of `task_add::tests` pass.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T02 Approach (checklist part A)

1. **The goal, in the world.** No feature files a 100th task or any task once Closed; the filer is told where the task goes.
2. **The constraints.** FR-001 to FR-003, FR-010, FR-013; D1 (the last open successor), D2 (the count, the lock), D3 (the line).
3. **Where each comes from.** G: the GM's "no feature growing beyond 100 tasks or something" and the two routes (request.md);
   the rest the spec's and plan's (FAITHFUL 2026-12-16).
4. **Do they describe the world here?** The count reads what `next_id` already reads (Technical Context, observed 2026-12-16); the
   tests build features of 98, 99 and 120 ids and a reserved id, measured 2026-12-17 (`make rust-test` of `task_add::tests`).
5. **The order.** Step 1 of D1, after D11 (a)'s Successors lines (8daf326e76, on staging), before the move tool (T03 to T06).
6. **The exits.** Green: SC-001's cases in `task_add/tests/cap.rs` and `closed.rs`. Red: what failed recorded and the task set
   down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task"`, measured 2026-12-17 (its log): format,
   tests (shared 1311, task 639 passed), the 33 dependent crates checked, the line bar and the task crate's coverage green; the shared
   crate's coverage red on 5 lines this change did not write (`builder_queue/policy/closed.rs` 121, 154, `policy/run.rs` 147, 162,
   `repairs/set_aside.rs` 129, from 477 T640 and T643, both open, their batch's to mend).
10. **Before moving a constant.** n/a: `TASK_CAP` is new.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A filer at 477 or 485 (past the cap) or a Closed feature is refused with the successor named, where
   today the box is kept (and, in a Closed one, offered by no walk).

**Found and left?**
- The count does not yet subtract the ids the task map records as moved out (D2's last clause): no map exists until T04 writes
  its reader and T05 the move; until a move runs no id is moved out, so the count is exact. Not fixed here: the map is T04's and the move
  T05's. Filed as T05 (a note folded under its box); lands before T07.
- The lane's carry on a refusal that names successors keeps its finding deferred (D1 says it files into the last open one); with
  477 past the cap every lane finding for it stays deferred. Not fixed here: the carry is the lane crate's, a mechanism of its
  own beyond step 1's unit. Filed as T10; lands before T07.
- `LANE_FEATURE` is still 477 (`rust/guard/shared/src/checks/arbiter.rs`): `make task-add F=main`'s message names a feature the
  cap refuses. Not fixed here: which feature the lane's asks go to moves with 477's close (D11 (f)). Filed as T11; lands before T07.

**Performance work?** no - the count re-reads what `next_id` reads (the same git shows), once more a filing.

**Decided by a measurement?** no.

### T09 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T09 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-17 -->
### T01 (a fresh container's PreToolUse hook compiled /diagram's l7r-gate in the foreground, 18:27:57Z to its cancel at 18:33:50Z, 2026-12-17)

- **Approach**: every hook-time gate query - `tool.rs`' `ask_gate`, `ask_gate_within` and `ask_gate_built`, whose every caller is a
  guard (no caller outside `rust/guard`, grepped 2026-12-17) - carries one environment (`hook_query`: `L7R_GATE_STALE_OK`,
  `L7R_GATE_NO_BUILD`, and the new `L7R_GATE_HOOK`), so it runs the binary there is, stale or not, and never compiles. With no binary
  of its own the launcher (`scripts/gates/l7r-gate.sh`) first tries its kept good build matching the tree's sources (461 T213's arm,
  unchanged), and else starts ONE detached build - none where a compile holds the tool profile (cargo's `.cargo-lock`) or a detached
  build of it runs (`tool/.gate-detached.lock`, held by the build to its end) - and exits 75 (`tool::UNBUILT`) at once. The guards
  skip their check on it: `pair_hooks`' four fail-closed reads (the glyph hour, the prerequisites, the clone's green stamp, a
  snapshot's gate) and `gate_write_hooks`' tree check now skip where they refused; the rest already skip on any non-zero exit (`review_round_hooks`, `check_bundle_hooks`
  refuses only on exit 1, `record_edit_hooks`, `engine_freeze_hooks`, `measure_hooks`, `builder_stop_hooks`' "gate-unanswered",
  `clone_sync_hooks`, `ledger_hooks`). Red first, measured 2026-12-17 (`make rust-test ONLY=` on the old launcher, asker and
  `pair_hooks` with the new tests): `tool::tests` failed 2 of 12, the new launcher test answering `(0, true)` after the cargo seam's
  foreground wait and the T180 test `(1, false)`, and `pair_hooks::tests` failed 1 of 21. Built here too: the
  folded `.tools-cache/` line of `.gitignore`.
- **Decisions**: (1) a STALE binary answers as is and starts no build - the GM's words are "if it's not compiled", and 477 T180 already
  ruled a stale binary answers a hook's query as well as a fresh one; (2) the gate-write guard's tree check (`gate_write_hooks`'
  `unseen`) skips on exit 75 like every other guard (the plan review of round 1: the GM's rule is to skip, his cost accepted in
  advance), pinned by `a_gate_not_built_skips_the_tree_check`; (3) the shared good
  build: a hook's query already reaches it where the tree's sources match it (the launcher's tools arms), so a per-tree build is now
  only ever the detached one, never a hook's wait - the three tool-profile copies' disk is left as it is (they are the trees' own
  builds, not the hooks').

### T01 Approach (checklist part A)

1. **The goal, in the world.** No hook waits on a compile: a query with no gate built skips its check and one detached build starts.
2. **The constraints.** 451 T452 and 467 T27 (the guard binary's own detached build and no-wait), 477 T180 (`ask_gate_built`).
3. **Where each comes from.** G: the GM 2026-12-17, "skip the hook if it's not compiled while then checking to see if a compile is in
   process, and then if it's not, then we can kick one off". O: the hook's run 18:27:57Z to 18:33:50Z.
4. **Do they describe the world here?** Yes: the launcher's no-binary path was the `stale` arm's foreground build (read 2026-12-17).
5. **The order.** None.
6. **The exits.** Green: `tool::tests` and `pair_hooks::tests` green with the red-first cases. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The launcher test: the first query answers 75 with no binary built, a second starts no second build (one
   cargo call), and the call after the detached build ends runs it.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A session's hook in a fresh container answers at once instead of minutes behind a compile.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-17 (feature 375 FR-044) -->
