# 511-lane-builder-followups-10 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T16 (502 T66's format round 1: `handed_in_passes`, on BUILDER_STOPS_READY_TO_LAND's card, changes the old rule with no ruling)

- **Approach**: the conversion wrote the code's pass for a handed-in task as a rule of the card. The old `decision.md` holds a builder of
  a started, open task the gate refuses and names no such pass, and none of 497 T03's task line, plan section, plan-review record and
  commit 7fb5f7c8ca gives a ruling, only a review's CLEAR. So the rule comes off the card and `not_ready_held` stands as decided. Its
  `why.md` paragraph says how the code tells an open task: a hand-in ticks its task in its own commit (486 T05), so one on record since
  the latest start is read as the tick where the session's tree stands behind it, the case 497 T03 mended. It says too where the
  code falls short: it passes a task its hand-in left open (`Leaves open:`, a build half). `history.md`'s 497 T03 entry is restated so,
  and an entry of this task's weighs the two readings. The two citations in `builder_stop_hooks.rs` and the `Asserts` line in its
  `tests.rs` name `not_ready_held`: comments alone, no behavior changed.
- **Cause**: the card was written from the code, not from the old decision. The verdict's other site of that cause, `cap_passes`, was
  mended on the card by the facts round; no task held its code fault, so T20 holds it with this one.

### T16 Approach (checklist part A)

1. **The goal, in the world.** The card states the hold as it was decided, and a reader learns from `why.md` where the code passes more.
2. **The constraints.** `old_rules_kept`, `why_no_ids` and `history_on_change` (`docs/process/process-format.md`); a light tree: documents and comments alone.
3. **Where each comes from.** O: `/diagram/.git/l7r-close-out/502-T66-format1.md`, its second `old_rules_kept` finding; O: `rust/gate/crates/land_hand_in/src/hand_in/own_tick.rs`, which hand-ins tick.
4. **Do they describe the world here?** Yes, read 2026-12-22: `own_tick.rs` ticks each task the message completes, none on a `Leaves open:` line and none of a build half; `handed_in` in the guard asks neither.
5. **The order.** Before the close-out's next format run. T20, the code's side, waits on nothing here.
6. **The exits.** Green: the first tier's checks and the next format run's `old_rules_kept`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `git grep handed_in_passes` finds no citation and no card rule, only this feature's records, and `check process-idents` is green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The card tells a reader that every handed-in task may stop unreviewed, which nobody ruled: the format finding.

**Found and left?**
- `docs/settings/process-citation-baseline.jsonl` still listed the guard's `ASK_LIMIT` and `WAIT_S` under paths the conversion had left, so `check process-idents` stood red on both rows (observed 2026-12-22, method: the check run in this tree): fixed here, both dropped by `--prune`.
- The guard passes more than was decided in two places: a task its hand-in left open, and under `background_held` any agent past the cap, not a builder alone. Visible effect: such an agent stops with its review unasked or its shell running. Not fixed here: a light tree compiles nothing. Filed as T20; lands before T14.

**Performance work?** no

**Decided by a measurement?** no

