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

