A fix-up is written on a batch bound for main, so `staging` lacks it, and work handed in meanwhile changes the same lines.

- `merged_at_hand_in`: left until the landing, a fix-up was what most often stopped main from being merged back, and a fresh builder then
  had to learn both sides. Its author knows one side already, and the batch's second check gives the time to resolve it in. The merge
  waits for the hand-in because the fix is not a commit before it.
- `batch_never_waits`: main is what the batch is for, and a conflict on `staging` is no fault of it. The price is that `staging` may hold
  a fix whose batch then fails again; `staging`'s own checks still run before `develop` moves.
- `conflict_is_the_builders`: the context cap's exception is there because the backstop makes the merge anyway. A new fix belongs to the
  batch, which that merge no longer reaches.
- `main_taken_as_backstop`: some conflicts have no fix-up in them, and some come from an ejection or a tick main gains after the fix.
  - A fix-up the lane's runner writes itself, a lint repair with no builder, goes through no hand-in and so is not merged early. The
    fault is filed as a task.
