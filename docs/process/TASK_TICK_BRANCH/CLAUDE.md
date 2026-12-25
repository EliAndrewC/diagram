A task is done when its box stands ticked on `develop`, ticked inside the hand-in that carries its work

- `done_on_develop`: a task is done once its box stands ticked on `develop`, where the owed list and task-time read it; one
  left open (`Leaves open:`) is owed its tick once its rests close, and one open under the ticked task it was built inside is
  owed it at once, a line of `make owed`.
- `tick_in_hand_in`: a hand-in ticks each task it completes or builds inside (`ALSO=`, a `Built here:` line of its CLEAR plan
  section, or the conversion its close-out task closes), in its one commit, every tick check asked but the landed check; a box already ticked is passed over, a build half
  ticks nothing. A refused tick refuses the hand-in.
- `hand_in_accounts_for_tasks`: a measurement's hand-in, or one whose message says work was "filed as" a task, is refused until its
  message names each of its tasks: on a `Completes:` line, or on a `Leaves open: T<n> -> T<m>` line, T<m> the open task that carries
  the rest. A task its procedure closes out is not asked.
- `tick_filed_to_staging`: `make tick` commits the tick's own writes and files them onto `staging` by ref, a stopped filing
  left for `COMMITTED=1`; refused in a pool tree, on `main`, or where the filing would file nothing.
- `promotion_ticks_nothing`: the promotion and the direct route onto `main` write no tick.
- `landing_ticks_nothing`: `make land` ticks nothing and asks a lane batch no tick check, a hand landing still asks them; a box
  still open is said, owed to `make tick`.
- `waits_read_develop`: a `waits=` is met by its task's box on `develop`, or its done commit in the handout's start tree;
  an unreadable `develop` meets none. The boxes offered stay `staging`'s.
- `eject_unticks`: an eject's revert unticks each task ticked by the ejected commit or after it; a tick not found stays,
  named `ticked`, its repair held open; an untick that cannot write stops the eject.

**No escape**: none has one; a tick's own refusals are `PLAN_REVIEWED_BEFORE_TICK`'s.
