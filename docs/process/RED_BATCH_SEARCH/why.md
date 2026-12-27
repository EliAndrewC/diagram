A split costs a run of the checks for each part, and its end ejects a change and sends a builder to repair it. Made where no change is the
cause, or read on the wrong one, it spends those runs and throws out sound work while the fault stays.

- `unnamed_red_not_split`: a fault no change holds alone is in every part or in none, so no split can end on its cause.
  - The two ends differ because of where the repair lands. A snapshot is `develop`'s, so a repair of `develop` answers it and its changes
    stay. A batch carried straight to `main` has no such repair, so its changes are ejected.
  - The next snapshot waits because it would hold the same fault.
  - Inside a split it holds too, or each half would be red in no unit again, down to one change.
  - A red on content no change of the batch wrote ends the batch first, where `develop` is past the snapshot
    (`FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms`).
  - Promotion is outside it: it wakes the session as it starts on such a red, and searches. Why it was left out is not recorded.
- `cut_at_chain_ends`: a part that ends inside a chain is a state no change handed in, a repair without the commit that mends it, and a check
  refuses it for a fault of the cut.
  - Only a repair has a chain, so that a large batch still has places to be cut.
  - A commit that mends a mender is not followed: that was the easier route, and a part can still end between those two.
  - A merge is no mender: what it brings is `develop`'s content and not a mend of the repair.
  - Because a part ends at a state some change handed in, a refusal on its files is read as its red
    (`FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing`).
  - Promotion's search is outside it: it reads no repair chains and may end a part at any commit. Why it was left so is not recorded.
- `chain_red_read_on_repair`: the commit that closes a chain is only where the search may stop. It may have mended what the repair laid, so
  it is no sign of who laid the red.
  - The units' names go first: ejecting a repair no unit names would hold out a change the record does not charge.
  - Read wrong, it costs one sound repair held out and one more search. The next search puts it right, since an ejected repair makes no
    chain and the parts then end at each of its commits.
  - Promotion's search has no need of it: each of its parts adds one commit, so the first red part's last commit is the one its
    step added.
- `red_suite_run_on_prefix`: `make hooks-changed` runs only the suites whose own hook changed (`HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier`).
  A suite broken by another file so first runs at the change that edits its hook, and that change would be charged.
  - Just before that change, only the hook checks are run. A suite red there is asked of `develop`: red there too, it is `develop`'s
    own and ejects nothing; else the search goes on for the change that broke it.
  - It is promotion's alone because validation runs the full `make hooks-test`, which already runs every suite whose content moved, its own
    hook changed or not.
  - Where a fix on `staging` mends the red meanwhile, the change is not spared.
  - It is idle while promotion's checks (`check-tier-checks`) hold no hook target. They have held none since 2026-12-21, set so over reds of
    the environment (history.md); putting the target back is a filed task.
- `red_stands_where_crates_unmoved`: the same tests over the same inputs fail again, and the run that says so takes 2 to 4 minutes while
  `develop` waits.
  - Every crate that failed has to stand unmoved, not one: the part takes the earlier run's output, and a red named there that the part
    lacks would be charged to its last change.
  - A crate that did not build names no test, and a red of another check has inputs no manifest states, so both are run.
  - `staging`'s tip and `develop` are still asked afresh (`RED_CHARGED_TO_ITS_CAUSE.asked_afresh`): there the question is whether the
    machine made the red.
