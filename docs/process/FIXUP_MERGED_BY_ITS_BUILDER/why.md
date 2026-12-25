A fix-up is written on a batch bound for main, so `staging` lacks it, and work handed in meanwhile changes the same lines.

- `standing_fixup_taken_first`: two batches can meet one red, and two builders mend it in different words on the same lines. One mend is
  then on main and the other on `staging`, and main stops on every such file as it is merged back.
  - How old the earlier fix-up is does not matter, since one made before the batch was cut and missing from it collides the same way.
  - Only a fix-up the lane carried to `staging` when its batch ended is named, known by its commit's subject. One that its builder had
    merged there already is not carried, so it is not named. The fault is filed as a task.
  - The brief tells the builder, and nothing checks that it was done.
- `merged_at_hand_in`: the fix-up's author knows one side of a conflict already, and the batch's second check gives the time to resolve
  it in. The merge waits for the hand-in because the fix is not a commit before it.
  - Hand-ins go to `staging` while the setting `hand-in-base` is `staged`, where the GM put it. At its other values they are applied to
    `origin/main` or to the coordinator's tree, and a fix-up is not merged into `staging` by its builder. No source gives a reason for
    that line.
- `batch_never_waits`: main is what the batch is for, and a conflict on `staging` is no fault of it. The price is that `staging` may hold
  a fix whose batch then fails again; `staging`'s own checks still run before `develop` moves.
- `conflict_is_the_builders`: the context cap's exception is there because the backstop makes the merge anyway. A new fix belongs to the
  batch, which that merge no longer reaches.
- `main_taken_as_backstop`: some conflicts have no fix-up in them, and some come from an ejection or a tick main gains after the fix.
  - A fix-up the lane's runner writes itself, a lint repair with no builder, goes through no hand-in and so is not merged early. The
    fault is filed as a task.
