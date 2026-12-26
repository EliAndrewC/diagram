A task is done when its box stands ticked on `develop`, ticked inside the hand-in that carries its work

- `done_on_develop`: a task is done once its box stands ticked on `develop`. One left open (`Leaves open:`) is owed its tick once its
  rests close; one open under the ticked task it was built inside is owed it at once.
- `tick_in_hand_in`: a hand-in ticks, in its one commit, each task it completes, builds inside (`ALSO=`, or a `Built here:` line of its
  plan section, CLEAR or owing no review) or closes out, every tick check asked but the landed check. A refused tick refuses the hand-in.
- `hand_in_accounts_for_tasks`: a measurement's hand-in, or one whose message says work was "filed as" a task, is refused until its
  message names each of its tasks: on a `Completes:` line, or on a `Leaves open: T<n> -> T<m>` line, T<m> the open task that
  carries the rest. A task its procedure closes out is not asked.
- `tick_filed_to_staging`: at `hand-in-base` `staged`, `make tick` commits the tick's own writes and files them onto `staging`. It is
  refused in a pool tree, on `main`, or where the filing would file nothing.
- `promotion_ticks_nothing`: the promotion and the direct route onto `main` write no tick.
- `landing_ticks_nothing`: `make land` ticks nothing; a box still open is said, owed to `make tick`.
- `waits_read_develop`: a `waits-on` is met by its task's box on `develop`, or by its done commit in the tree the handout starts from.
- `eject_unticks`: an eject's revert unticks each task ticked by the ejected commit or after it.

**No escape** for a session. `make tick`'s `--landing` form passes the refusal on `main`; nothing calls it. A tick's own refusals are
`PLAN_REVIEWED_BEFORE_TICK`'s.
