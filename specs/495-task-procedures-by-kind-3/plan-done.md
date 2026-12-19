# 495-task-procedures-by-kind-3 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-19 -->
### T16 (a hand-in refused a correct change to a check it asks: 490 T96, 2026-12-19)

- **Approach**: at `hand-in-base` `staged`, `make builder-done` runs the coordinator's built tool (`L7R_GATE_STALE_OK`, 462 T592). Five
  delta checks are asked there: md-size, comment-form and process-idents in process, spec-lint and audit-register through a launcher
  that inherits the pin. Where the work changes a check, the reader it replaces judged it. `hand_in/own_check.rs` now reads the work's
  changed paths against its base: where one is a source of the `checks` crate, or of a crate it links by path in the tree's manifests
  (`build::closure::reached`, taken out of `gaps` in the `core` crate), all five are asked of the tree's own build by the standing
  `Land::own_tools` (477 T85), which inherits no tool pin and so builds first where stale. Any other hand-in is asked as before.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map drawn | | | | |

### T16 Approach (checklist part A)

1. **The goal, in the world.** A builder whose change corrects a check hands it in, judged by the check as corrected.
2. **The constraints.** 462 T592: no lint, no gate and no claims at the hand-in. This adds no check; it changes which build answers the
   ones already asked. That a hand-in builds nothing stays true but for work that changes what the checks are built from.
3. **Where each comes from.** The defect: O, 490 T96's hand-in, as the task line records it. "The tree's own build's answer is the one
   to take": the task line.
4. **Do they describe the world here?** Two flow cases ran red on the old code, 7 passed and 2 failed, measured 2026-12-19 (`make rust-test`
   of the lane crate's `flow::tests::hand_in`): one refused by the older reader, one handed in though its own build refuses it.
5. **The order.** Before 490 T98, which meets it.
6. **The exits.** Green: both flow cases and the module's own test pass, and `make builder-checks` over core, land and lane. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing. The cost is a tool build at the hand-ins that need one: median 71 s, ninetieth percentile 359 s over 530
   builds (observed 2026-12-19, method: the `tool-build` phase lines of `l7r-events/`). 71 of 1,428 commits on `staging` since
   2026-12-16 changed such a source (observed 2026-12-19, method: `git log` by path). Asking the old reader first and building only on its refusal is cheaper, and was not
   taken: a check made stricter would pass here on the old reader's word.
9. **Done, measured.** The two flow cases pass with the change, in runs of 880 tests of land, 171 of lane and 115 of core, none failing
   (measured 2026-12-19 (`make builder-checks`)).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the hand-in's own rule (489 T85) to refuse what the lane's gate would: the lane, on the tree's build, would pass it.

**Found and left?** none. The wording-only check and the tick, which the hand-in also runs, are the hand-in's own code and no
`l7r-gate check`, so the tree's build has no such answer to give; they stand as they were.

**Performance work?** no.

**Decided by a measurement?** no.

