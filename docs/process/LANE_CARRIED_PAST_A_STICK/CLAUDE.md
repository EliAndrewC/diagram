A lane stuck where waiting alone cannot free it is carried on through the repair, or the repair is given an owner

Promotion's snapshot is cut short of a hand-in that waits (`DEPENDENT_WAITS_FOR_REPAIR`). A cut is stuck where what it holds is red until
something behind it comes in.

- `stuck_run_whole`: where the search for a red's change ends on one that cannot be ejected, the red's own source files are named and the
  round arbiter is asked, once. While that change stands between `develop` and `staging`, no later red snapshot is searched and the arbiter
  is not asked again. No escape: repair the named files on `staging`, or carry by hand on the ruling.
- `cut_carried_through_repair`: a cut goes on to the repair behind it, and no further, where it holds a stuck change and an ejection's
  revert, a red change that could not be reverted, or a red seen mended on `staging`. For a red whose tests were seen to pass at
  a tip of `staging`, the cut goes to that tip; for a repair answered by hand, to `staging`'s tip. With several such reds it goes to the
  furthest mend. Where a red whose repair is open lies on the way to a mend, nothing is run until that one is answered.
  A cut that holds a red nothing answered, on its way or in `develop` already, has that red's tests run on `staging`'s tip first; where
  they pass, it goes there.
- `red_cut_not_rerun`: a cut that ran red is not run again when `staging` moves behind it. What frees it is a repair or mend it is carried
  to, or a carry by hand. No escape: no command runs it again.
- `carried_by_hand_on_ruling`: `make tier-carry C=<commit> REASON="... ask:<trigger>"` has a cut at or before that commit run to `staging`'s
  tip. It is refused unless a recorded ruling of the round arbiter's holds the trigger and names the commit, and the commit is on `staging`
  and not on `develop`. No escape: `make arbiter-ask` first.
- `stalled_main_owned`: a taking of main that has kept a validation batch from forming for 15 minutes (`OWED_S`, a GUESS) wakes the session,
  unless a builder holds its repair. The line names the open repair, or the one already answered on `staging`; where there is neither, the
  lane files one, once for each pair of `develop` and main. No escape: it ends when `develop` holds that main.
