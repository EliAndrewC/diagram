# 497-lane-builder-followups-6 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-19 -->
### T02 (filed 2026-12-19: `make builder-next` offered 495 T40 with both tasks its line waits on open)

- **Approach**: `LANDS` (`rust/guard/shared/queue/src/guards/set_down_hooks.rs`) read a `(waits: ...)` clause as a landing only
  where it named one task or one range, so `(waits: T38, T39 land)` was read as no wait. It now takes a list of tasks and ranges,
  joined by commas, `and` or both, and `landing` (`set_down_hooks/day.rs`) tests a task id against each of them. That one reading
  serves the set-down refusal, the scheduling policy (an unlisted task) and the builders' queue (`builder_queue/lined.rs`), so all
  three hold such a task until the last of its waits lands; the form `a full day after T2, T4 land` is read with it.
  `make prioritize` (`rust/gate/crates/task/src/pool_hold/run/prioritize.rs`) already read every task in the clause: its code is
  unchanged, and a test now pins that. Red first, 2026-12-19, `make rust-test` over the two changed test modules on the old code:
  116 passed, 2 failed, the first offering T40, T41 and T42 beside T37.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the list read by `landing` | `a_wait_clause_naming_several_tasks_holds_until_the_last_lands`, `a_clause_naming_several_tasks_joins_each_to_its_entry` | n/a | none | n/a |
| `make prioritize` pinned | `a_wait_clause_naming_several_tasks_pulls_each` | n/a | none | n/a |

### T02 Approach (checklist part A)

1. **The goal, in the world.** A task whose line waits on several tasks is offered only once all of them have landed.
2. **The constraints.** `POOL_TREES_KEPT_BUSY.decision_clears`; a clause that does not parse is still no wait, failing toward a start
   the session sees named (451 T102).
3. **Where each comes from.** O: the runner's offer of 495 T40 on 2026-12-19 at 16:27Z.
4. **Do they describe the world here?** Of the leading wait clauses in `specs/*/tasks*.md`, those of 495 T40, T41 and
   T42 alone name a list, each in the comma form, measured 2026-12-19 (a grep of every such clause). The `and` forms are read too, being the other plain way to write one.
5. **The order.** The fix first; the three holds are cleared once it is on `develop` (below).
6. **The exits.** Green: the tests above pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above, and 495 T40 to T42 passed over as waiting with their holds cleared.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The runner tried to brief a task whose inputs did not exist yet.

THE HOLDS. 495 T40, T41 and T42 stand on `make pool-hold`, which the task line says to clear with this fix. `make builder-next` runs
`develop`'s tools build, so clearing them before this fix is on `develop` would have the old reading offer T40 again. The builder
clears none; its report gives the session the command to run once the fix is there.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-19 -->
