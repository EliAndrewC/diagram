A validation batch's fix-up starts from those `staging` already holds, and its builder merges it there as it hands in

- `standing_fixup_taken_first`: each fix-up that an ended batch left on `staging` and this batch lacks is taken into the builder's tree
  before anything else (`git cherry-pick -n`, the brief's `HEAD START` lines). The red is then run again, and only what still stands is
  fixed.
- `merged_at_hand_in`: a fix-up's `make builder-done` moves the batch onto the fix, then merges the batch with its fix into `staging`. It
  applies where hand-ins go to `staging`.
- `batch_never_waits`: the batch is checked again at once, whatever the merge comes to. A merge that fails for any reason but a conflict
  is said and left, nothing owed.
- `conflict_is_the_builders`: a conflict stays in the builder's tree, the files named (exit 4). The builder resolves each so that both
  sides' work holds, stages it and runs the same command again. A new fix is not made there: it is the batch's next fix-up's. A builder
  past the context cap (300,000 tokens, measured, `BUILDER_CONTEXT_CAP.cap`) leaves the conflict.
- `main_taken_as_backstop`: main is still merged into `staging` after the landing, and brings whatever the builder's merge did not.

Nothing is refused, so there is no escape.
