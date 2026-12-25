A builder's tree starts at `develop`, and a task whose line `develop` lacks is passed over when work is handed out. Left to the promotion,
a new task would wait for `staging` to run green, and a red `staging` makes that wait unbounded, for a file no check of code reads.

- `record_laid_at_once`: the line is drawn at the record because the promotion's checks are there for code, and a filing of the record
  holds no engine code and no Rust. What the filing owes was asked on its way to `staging`.
  - One other path holds the whole filing back, not its part: no source gives a reason for not splitting it.
  - A decision's `refs.json` is made from the whole tree. Were it a ground to wait, no line naming a decision could be filed at once; were
    `staging`'s copy laid, it would be wrong on `develop`, and a landing of `develop` would be refused for it.
  - With `start-base` at `origin` trees  || { [ "$(( $(date +%s) - ${L7R_WAIT_T0:=$(date +%s)} ))" -ge 5400 ] && { echo "WAIT TIMED OUT after 90 min (no-poll ceiling): what this waited for never came - look at the producer, and wait again if it is still working"; exit 4; }; }do not start at `develop`, so nothing is laid and nothing said.
- `own_change_alone`: a hand-in's line belongs with its code: on `develop` alone it would say a thing is built that is not there.
  `staging` takes the commit first because the promotion moves `develop` along `staging`; a `develop` that `staging` lacked would stop it.
- `conflict_laid_as_addition`: tasks of one feature share files, so two filings that have nothing to do with each other conflict at the
  end of the same `tasks.md`, `plan.md` or `queue.txt`. A new task is new whichever text stands beside it. A changed line has two versions, and
  only the merge on `staging` can say which holds.
  - A change of what stands that merges without a conflict is laid too: the ground to wait is the conflict,
    not the change. That is what the code does, not a ruling; an open task is to send such a change through `staging`.
  - The rule is a stopgap. Once every task is a file of its own no two filings share one, and the code of this rule goes.
- `waits_where_it_would_break`: each ground is a `develop` that would then be wrong, or would turn a later batch red.
  - A close or a reopening moves a feature's files, where the lay is made for files added or edited.
  - git's merge can read a doubled task line taken out of `staging` as the removal of the one copy `develop` holds, which would take the
    task from both.
  - The plan check judges a ticked task by its review record and its plan section, so a tick laid without them makes the next snapshot
    red. The missing record is not laid beside it, since the filing it came in was held off `develop` for a reason.
  - What the landing would refuse is asked again of the commit laid, since `staging` may hold a review that `develop` lacks.
- `green_promoted_over_filings`: filings reach `develop` all day, so a promotion that gave way to each would throw away minutes of green
  checks for a change they do not read. The merged tree itself was run by no check; that is accepted because all it adds to the green one
  is the record. A move by code is no such case: that code has not been checked with the snapshot's.
