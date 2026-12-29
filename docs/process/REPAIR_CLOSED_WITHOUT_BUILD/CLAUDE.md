A lane repair with nothing left to build is closed without a builder, and only on evidence that nothing is left

`make repair-moot R=<repair> REASON="<why>"` closes it: the repair counts as answered, no builder is briefed on it again, and
`make tick` takes the tasks it held. What it asks turns on the repair:

- `change_stands`: each ejected change has its patch on `origin/main`, or else on `staging`, and at least 0.75 of the code lines it
  adds still standing there (a GUESS, between measured figures). A line reworded by later work counts as standing; one its own
  revert took out does not. A change of documents of the record alone needs its patch only, and one that only deletes code is refused.
- `red_since_passed`: a repair of a red that names no change is closed by a green run made after it was filed: a full correctness run of a
  snapshot holding the red one, or the red tests alone on `staging`'s tip.
- `main_repairs_apart`: a repair of a stopped taking of main is closed by its hand-in alone; one of a snapshot that did not merge with main,
  once `origin/main` holds the snapshot, if main lacked it at the filing.
- `arbiter_ruled_moot`: `RULING=ask:<trigger>` closes any open repair, a running batch's fix-up too, on the round arbiter's ruling, a
  `continue` or an `accept` whose own words name the repair and call it moot.
- `ruled_work_done`: a repair filed on an arbiter's ruling that asks more than putting the change back is closed only by the work it asked
  for: `BY=<commit>`, a hand-in made after the ejection, or a commit on `origin/main` or `staging` since the filing, found by the command,
  whose message names the repair and cites an `ask:<trigger>` the arbiter ruled `continue` or `accept`.
- `fixup_ends_with_batch`: a batch's fix-up is closed on its batch having ended, or on a ruling (`arbiter_ruled_moot`), and on nothing else.
  Its commits are kept under `refs/karo/fixup-ended/<batch>`.
- `ended_fixup_tree_freed`: `make lane-end` also frees the tree held for the ended batch's fix-up, its uncommitted work kept first at that
  same ref. The tree stays held, and the reason is said, where its builder is at work, where another tree holds some of the same tasks, or
  where the work cannot be kept.
- `lane_closes_plain_cases`: the lane closes by itself a repair whose changes all stand on `origin/main` and that no builder holds, and an
  ended batch's fix-up whose commits were all carried or were filed as a repair of their own.
- `same_red_kept_once`: of two open repairs of a red merge the lane closes the later as the first's duplicate.

**Refused**, with nothing written: anything short of that, what is missing named. There is no escape. Instead: build the repair, or ask
the round arbiter whether it is moot (`make arbiter-ask`).
