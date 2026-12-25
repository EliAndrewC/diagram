A lane repair with nothing left to build is closed without a builder, and only on evidence that nothing is left

`make repair-moot R=<repair> REASON="<why>"` closes it: the repair counts as answered, no builder is briefed on it again, and
`make tick` takes the tasks it held. What it asks turns on the repair:

- `change_stands`: each ejected change has its patch on `origin/main`, or else on `staging`, and at least 0.75 of the code lines it
  adds still standing there (a GUESS, between measured figures). A line reworded by later work counts as standing; one its own
  revert took out does not. A change of documents of the record alone needs its patch only, and one that only deletes code is refused.
- `red_since_passed`: a repair of a red that names no change is closed by a green run made after it was filed: a full correctness run of a
  snapshot holding the red one, or the red tests alone on `staging`'s tip.
- `arbiter_ruled_moot`: `RULING=ask:<trigger>` closes a repair on the round arbiter's ruling, a `continue` or an `accept` whose own words
  name the repair and call it moot.
- `ruled_work_done`: a repair filed on an arbiter's ruling that asks more than putting the change back is closed only by the work it
  asked for: `BY=<commit>`, a hand-in made after the ejection, or a commit since the filing that names the repair and cites a ruling
  that closes it.
- `fixup_ends_with_batch`: a batch's fix-up is closed on its batch having ended, and on nothing else. Its commits are kept under
  `refs/l7r/fixup-ended/<batch>`.
- `lane_closes_plain_cases`: the lane closes by itself a repair whose changes all stand on `origin/main` and that no builder holds, and an
  ended batch's fix-up whose commits were all carried or were filed as a repair of their own.
- `same_red_kept_once`: of two open repairs of a red merge the lane closes the later as the first's duplicate.

**Refused**, with nothing written: anything short of that, what is missing named. There is no escape. Instead: build the repair, or ask
the round arbiter whether it is moot (`make arbiter-ask`).
