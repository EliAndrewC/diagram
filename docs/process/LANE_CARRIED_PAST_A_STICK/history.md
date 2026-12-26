## A search that ends where nothing can be ejected (2026-12-02, 468 T76)

- **Weighed**: each later snapshot searched as any red one is, or run whole with its reds named by their files.
- **Rejected**: the search: check-669, check-670 and check-671 each ended on one change that could not be ejected, while the real reds
  stood behind it unnamed.
- **Taken**: `stuck_run_whole`.
- **Reopens**: a red left standing behind a stuck change because only its file was named.

## A taking of main that nobody holds (2026-12-13, 477 T476, `ask:take-main-stall-1a64a0691d`)

- **Weighed**: the lane saying only that it forms no batch, or finding who has the repair and filing one where nobody does.
- **Rejected**: the word alone: main stood over 75 minutes with 15 hand-ins waiting, the repair r489 closed and `develop` unmoved, and the
  session had no command to file another.
- **Rejected**: a second repair beside an open one: two builders on one conflict (477 T476's plan section).
- **Taken**: `stalled_main_owned`; `OWED_S` 900 s, the bound 477 T314 had set for any state in which no batch forms.
- **Reopens**: in the span of the last 200 landed tasks, the session woken more than 2 times (1%) for a taking that promotion then settled
  within five minutes (both a GUESS; a bound, each wake taken as a task of its own); or one stalled past the bound and not said.

## The cut that could not go green (2026-12-13, 477 T500, `ask:tier-dcd61d460b-no-carry`, `ask:tier-cut-1e9f056751`)

- **Weighed**: a restart of promotion's runner; every snapshot taken at `staging`'s tip; or the cut carried to the repair, with a command for
  what the lane does not see. And a red cut run again each time `staging` moves, or left.
- **Rejected**: the restart: it moved the cut one revert further, onto the next that could not go green.
- **Rejected**: always the tip, which the first ruling had asked for, for the reason `cut_carried_through_repair` has in `why.md` (477
  T500's plan section).
- **Rejected**: the red cut run again: check-2527 to check-2536 were ten runs of one cut, about 10 minutes each, red on the same known case
  (`ask:tier-dcd61d460b-no-carry`).
- **Taken**: `cut_carried_through_repair`, `red_cut_not_rerun` and `carried_by_hand_on_ruling`.
- **Reopens**: in the span of the last 500 landed tasks, more than 5 carries by hand (1%, a GUESS; a bound, each carry taken as a task of
  its own), each one a repair the lane did not see.

## No second repair for one conflict (2026-12-17, 477 T652)

- **Weighed**: a repair filed for each stalled taking that no open repair names, or none where its own conflict repair was answered.
- **Rejected**: one for each: r578 was filed beside r577 for one main, and its builder found nothing to hand in.
- **Taken**: `stalled_main_owned` as it stands, naming the answered repair.
- **Reopens**: a taking whose repair was answered and which promotion never brought to `develop`.

## A red change that could not be reverted (2026-12-20, 497 T61, `ask:tier-494-T22-stuck`)

- **Weighed**: the cut carried only through the repairs of reverted changes, or through that of a red change left on `staging` too.
- **Rejected**: the first alone: check-3360 was cut before the repair r660 and was red a third time for the same case.
- **Taken**: `cut_carried_through_repair`, for such a change whether a search was stuck on it or not.
- **Reopens**: a cut carried past a repair that did not mend the red.

## A fix no repair entry names (2026-12-23, 519 T29)

- **Weighed**: a mend known only by the repair filed for it, or also by the red's tests passing on `staging`'s tip.
- **Rejected**: the entry alone: check-3772 ejected a change whose fix was on `staging` already, which cost a promotion and 14 minutes with
  `develop` held (519 T29's line). check-3781 charged one the same way, and check-3782 was cut before the mend and red again (commit
  `12bf873058`).
- **Taken**: `cut_carried_through_repair`, to the tip those tests passed at.
- **Reopens**: a red promoted because a test that passed at the tip did not cover it.

## An ident of its own (2026-12-25, 528 T32)

- **Weighed**: `DEPENDENT_WAITS_FOR_REPAIR`, `RED_CHANGE_TAKEN_OFF_STAGING`, `ROUND_ARBITER_RULES_AT_TRIPWIRE`, `COORDINATOR_KEPT_AWAKE`,
  or an ident of its own; and the stalled taking of main apart from promotion's rules, or with them.
- **Rejected**: `DEPENDENT_WAITS_FOR_REPAIR`: it says which hand-ins wait and when the wait ends. These rules say when a cut must not stand
  although the wait goes on, and either could change without the other.
- **Rejected**: `RED_CHANGE_TAKEN_OFF_STAGING`: it says how a red change leaves a branch, and these begin where none can.
- **Rejected**: `ROUND_ARBITER_RULES_AT_TRIPWIRE`: it gives the ruling its force; what this one command asks of a ruling is not weighed there.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: the wake is its own, but filing the repair, and once, is not about waking.
- **Rejected**: two idents: both answer one fault, a retry nothing can end, with one answer.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-52-56Z/` - before the rules, to 2026-12-13, 21 of 2,029 snapshots ran a commit again over
    the same `develop`, 15 of them one cut's; since, 3 of 1,334, each after a stop of the runner that cut its run short. Since then the arbiter
    was asked over 6 stuck searches, 4 carries were made by hand over 598 promotions, and 3 mains were said stalled.
- **Reopens**: a state found in which the lane tries again for ever and which this card does not name.

## Several mended reds in one cut (2026-12-26, S1788)

- **Weighed**: the first mend found, or the mend of every red the cut holds; and a cut carried over a red whose repair is open, or held.
- **Rejected**: the first mend found: check-4052 was cut short of r724's mend, since an earlier red's mend stood in the cut already.
- **Rejected**: carried over an open red: check-4051 ran 6.4 minutes to go red in the tests r724 was open for.
- **Taken**: `cut_carried_through_repair`, to the furthest mend, and held at an open red.
- **Reopens**: a snapshot red in tests whose mend stood on `staging` when it was cut.

## A red that nothing answered, in `develop` or on the way (2026-12-26, S23)

- **Weighed**: a cut over a red with no ejection, repair or mend on record run as it stands, or that red's tests run on `staging`'s tip first.
- **Rejected**: run as it stands: on 2026-12-25 `develop` was moved by hand over check-3923's red, its mend further on `staging`, and
  check-3925 was cut short of the mend, red in the same two checks after 8.3 minutes, with two innocent changes named.
- **Rejected**: every cut over such a red carried to the tip unasked: the tip may be red in it too, and then only the cut is the shorter run.
- **Taken**: `cut_carried_through_repair`, the red's tests run once a tip.
- **Reopens**: a snapshot red in tests whose mend stood on `staging` when it was cut.
