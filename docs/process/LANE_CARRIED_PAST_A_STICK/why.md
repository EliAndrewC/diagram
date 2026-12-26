The lane tries again by itself, so a state that no later try can change looks like work: it runs, goes red and runs again, and nothing
reaches main. These rules find the states that waiting does not end, and give each its way out.

- `stuck_run_whole`: such a change is one ejected already, or a revert. A search past it would charge the change after it with its red.
  The price is that a red a search could have placed is named by its file alone until a whole snapshot is green.
- `cut_carried_through_repair`: a cut at the revert of what `develop` holds is red by construction, and the repair that puts the work back
  lies behind the cut, where no snapshot would reach it.
  - It stops at the repair because a red hand-in further on, which nothing would search for, would hold back a prefix that could be promoted.
  - The hand-ins carried past their wait are not charged with a red, since what they were built on is still out.
  - A repair is known by the ejection it answers or by its task, and one ejected in its turn by its own repair. A mend known by
    neither is seen only by the red's own tests passing on `staging`'s tip. A repair answered by hand names no commit to stop at.
  - Over an open red neither prefix can be green: the shorter lacks the mend, the longer holds the open red.
- `red_cut_not_rerun`: the same commits give the same red. A run that a stop of the runner cut short gave no result, so it is outside the
  rule and is run again. A flaky red is inside it, since only the red is read; no source weighs that case. It is asked of the cut and not
  of `staging`'s tip alone, which moves with every hand-in while the cut stands.
- `carried_by_hand_on_ruling`: the lane does not see every repair, and a ruling to go past a commit needs a command that carries it out.
  - It asks for a ruling because it passes over every wait up to the tip and not only the stuck one. The ruling must name the commit, so
    one given for another stick opens nothing.
  - It waives no check: the whole snapshot is run, and a red there holds `develop`.
- `stalled_main_owned`: a batch cannot form while `develop` lacks a main that does not merge clean with it, and the wait is normally
  short, promotion bringing that main. Where its repair has closed and `develop` has not moved, nobody has it.
  - `OWED_S`, 900 s, is a GUESS set beside a measurement: promotion's slowest run of the day it was set took 15.4 minutes, and a wait on
    one run is no stall. It is the bound of every state in which a batch does not form, and was set for those.
  - A repair filed here closes when `develop` holds that main. Closed when `staging` does, as others are, it would close at once with the
    stall unended.
  - It is filed once, because one answered while the stall goes on did not end it, and the reason is the session's to find. None is filed
    beside one answered on `staging`: what is owed there is promotion, not a builder's work.
  - One open that nobody holds is said again each time a builder lets it go, since a tree can be given back with the repair unfinished.
