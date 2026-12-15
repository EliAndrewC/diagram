A task is done when its box stands ticked on `develop`, ticked inside the hand-in that carries its work

**Run by** `make builder-done` (`land --hand-in`), `make tick` (`land --tick`), the lane's promotion and landing, `make land`,
the ejection's revert and the builder queue's reads.

- `done_on_develop`: a task counts as done once its box stands ticked on `develop`; `main` adds nothing to it. The queue's
  owed list and the task-time measure's landing read it there.
- `tick_in_hand_in`: a hand-in ticks each task its message completes (its `Completes:` and `Leaves open:` lines) and each it builds inside it (`Built here:`, `ALSO=`) in its
  tree before its one commit, every check of the tick run but the landed check; a box already ticked is passed over, and a
  build half ticks nothing. A refused tick refuses the hand-in: nothing committed, `staging` unmoved, the tick's words said.
- `tick_filed_to_staging`: `make tick`, a tick no hand-in carries, commits the tick and its archive move and files that
  commit onto `staging` by ref, never onto `main` or `develop`; in a builder's pool tree it is refused, naming
  `make builder-done`.
- `promotion_ticks_nothing`: the correctness tier's promotion and the lane's direct route onto `main` write no tick; the
  promotion writes its `promoted` line alone.
- `landing_ticks_nothing`: `make land`, a lane batch's or by hand, ticks nothing and asks a lane batch no tick check; a box
  still open is said once, its tick owed to `make tick`.
- `waits_read_develop`: a queue entry's `waits=` is met by its task's box on `develop`; one ticked on `staging` alone is owed
  its promotion and meets no wait, and a `develop` that cannot be read meets none. The open boxes offered stay `staging`'s.
- `eject_unticks`: an ejection's revert unticks, in its one commit, each task whose tick is the ejected commit or after it:
  the box open again, its archive part taken out, its plan section back; a tick not found is left and named.

**No escape**: none of the seven has one. A tick's own refusals and their escapes are `PLAN_REVIEWED_BEFORE_TICK`'s.
