The builder who writes a validation batch's fix-up merges it into `staging` in the same hand-in

- `merged_at_hand_in`: a fix-up's `make builder-done` moves the batch onto the fix, then merges the batch with its fix into `staging`. It
  applies where hand-ins go to `staging`.
- `batch_never_waits`: the batch is checked again at once, whatever the merge comes to. A merge that fails for any reason but a conflict
  is said and left, nothing owed.
- `conflict_is_the_builders`: a conflict stays in the builder's tree, the files named (exit 4). The builder resolves each so that both
  sides' work holds, stages it and runs the same command again; a new fix is not made there. A builder past the context cap leaves it.
- `main_taken_as_backstop`: main is still merged into `staging` after the landing, and brings whatever the builder's merge did not.

Nothing is refused, so there is no escape.
