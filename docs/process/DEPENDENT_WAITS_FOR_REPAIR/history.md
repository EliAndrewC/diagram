## Held, not thrown out with it (2026-12-02, 470 T36)

- **Weighed**: a hand-in built on an ejected change ejected with it, or held on `staging` until the repair is in; and its dependencies
  read from its task line, or from what its base held.
- **Rejected**: ejecting it too: putting it back would have to wait on the repair all the same, across the lane, the task and the queue code
  (commit cd13ad4a11's decisions).
- **Rejected**: the task line: the hand-in that was wrongly ejected did not name the change it was built on.
- **Taken**: `held_where_it_stands`, `read_from_its_base`, `nothing_passes_it` and `lifted_by_repair`.
- **Reopens**: a hand-in ejected by promotion for the absence of what it was built on.

## A change with no repair to wait for (2026-12-02, 470 T64)

- **Weighed**: the wait ended by naming the ejected change, or ended by itself where the arbiter's ruling files no repair.
- **Rejected**: ending by itself: every ruling files a repair, an `accept` too, and that repair cannot be closed on evidence while the
  change stays reverted (commit 456e6e3642's decisions, read from the code; 470 T64's line had supposed a ruling that files none).
- **Taken**: `make repair-moot C=`, on the card's last lines.
- **Reopens**: a wait ended so whose hand-in was then red for what was missing.

## The same wait in a batch for main (2026-12-08, 477 T175)

- **Weighed**: a hand-in carried alone, carried behind the change it is built on, or held.
- **Rejected**: alone: a repair carried without the change under it stopped in conflict.
- **Taken**: the batch's half of `nothing_passes_it`: held, unless the repair is in the batch.
- **Reopens**: a batch stopped in conflict over a change its hand-in was built on.

## Documents let through (2026-12-18, 494 T52)

- **Weighed**: every hand-in held alike, or one of documents alone let through.
- **Rejected**: all alike: three hand-ins of documents held 19 commits for a code repair none of them needed.
- **Taken**: `documents_wait_for_nothing`.
- **Reopens**: a hand-in of documents alone found red for a change it was built on.

## A red change that cannot be reverted (2026-12-20, 497 T61)

- **Weighed**: a snapshot run through such a change before its repair is in, or stopped short of it.
- **Rejected**: run through it: the next snapshot was red in the same case and ejected another change for it.
- **Taken**: `unreverted_waits_too`.
- **Reopens**: `develop` held by such a change whose repair no one is building.

## A repair ejected in its turn (2026-12-24, 526 T11 and 526 T27)

- **Weighed**: an ejected repair that never answers, or one that answers where its work still stands or was itself mended.
- **Rejected**: never: promotion stood still behind a repair that `develop` already held, until it was mooted by hand.
- **Taken**: the second half of `lifted_by_repair`.
- **Reopens**: a wait that stands though the work it waits for is on `staging`.

## An ident of its own (2026-12-25, 528 T19)

- **Weighed**: which decision owns the wait, which cited none: `EJECTED_COMMITS_ONE_REPAIR`, or an ident of its own.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it says which repair takes an ejected change, and joining repairs or not would not mean
  weighing again what becomes of the work built on one.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-31-04Z/` - 43 waits of a hand-in on an ejected change since 2026-12-03, and 6 of a red change on
    its own repair; the hand-in reached `develop` a median 80 minutes after its wait was said, the longest 1,225; 2 were ejected
    meanwhile, both by a batch for `main` and neither by promotion.
- **Reopens**: a rule about work built on an ejected change found in the code that this card does not hold.

## The wait covers a change held for the round arbiter (2026-12-26, S1245)

- **Weighed**: a further attempt after 497 T44 and 497 T61, not enough because both know a red change left on `staging` by its repair entry
  alone: the wait read from those entries, or from the `eject` line of a held change too.
- **Rejected**: the entries alone: a held change files none until its ruling, so promotion would run past it and charge its red to a change
  behind it.
- **Taken**: `unreverted_waits_too`, for a held change that nothing reverted as well: until the ruling its repair is named by the arbiter's
  trigger, then by the repair the ruling files.
- **Reopens**: a wait on a held change that stands though its ruling's repair is on `staging`.
