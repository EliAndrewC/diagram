An urgent fix goes ahead of the queue on its own tests, onto `main` or, where promotion is red by chance, `develop`

- `named_expedite`: only a change the GM has called an expedite goes this way; a session never calls one itself. An urgent change he has
  not named goes to `main` by the usual route, through `staging` and its promotion. A small fix made by hand takes that usual route too and
  is no expedite: `HAND_EDIT_CHECKLIST_ANSWERED.small_or_not_by_hand`.
- `broken_gate_gone_round`: the one exception for `main`. A fix that could reach `main` only through the gate or the promotion it mends goes round it as
  soon as the cause is known, with no word of the GM's asked. File it `[blocking]` (`make task-add BLOCKING=1`): its hand-in is run first in its
  snapshot, and once green `main` takes it at once. Where the fault stops that run too, push it by `gate_excused`, the reason naming the gate
  and the cause, and tell the GM. `own_tests_first` and `gate_owed_after` hold.
- `own_tests_first`: the tests of the crates it changes are run and green before it is pushed.
- `gate_excused`: on the gated push, a reason excuses the two conditions that ask for a full local `make done`,
  `green-local-since-edit` and `merged-engine-green`. The line printed keeps what was excused. The feature's own completeness and a merge
  conflict are never excused.
- `gate_owed_after`: the full `make done` runs on `main` once the change is there, and what it finds is fixed there.
- `develop_for_chance_red`: the session puts a fix onto `develop` ahead of what waits on `staging`, with no word of the GM's asked, by
  `make develop-fix` alone. The fix stands on `staging`, and it mends a fault that turned a promotion batch red for no change's fault,
  such as a chance test. The command refuses a batch with no red run in the lane's log and asks why the red is no change's fault; that
  answer is the session's own judgment. Any other change takes its turn.
- `develop_tests_first`: the fix alone, on `develop`, passes the tests of the crates named, run afresh, and every check promotion runs. A
  red moves nothing: mend the fix, hand it in and run the command again.

**Escape**: `EXPEDITE_OK="<reason>"` on the push, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks. It is what opens
`gate_excused`; one word opens nothing. No check holds the other four rules for `main`. The two for `develop` have no escape: a fix they
refuse waits for its promotion.

Kept by hand, cited nowhere: `named_expedite`, `own_tests_first`, `broken_gate_gone_round` and `gate_owed_after`, by the session that pushes the fix.
