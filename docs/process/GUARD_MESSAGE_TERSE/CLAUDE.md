A guard message keeps within its kind's length budget; a list in one shows a few items and the command for the rest

- `budget_by_kind`: a notice a guard suite renders is held to `NOTICE_BUDGET` (900 characters, a GUESS), a refusal or a block
  to `REFUSE_BUDGET` (1,800, a GUESS). Past it, `make guard-messages` and the full `make hooks-test` are red naming the
  message, its key, length and budget and the fix: cut it and have `message-check` review it. Escape: a `message-check` PASS
  that ruled every word NEEDED, recorded with `OVER="<its reason>"`. A wording past its budget is never baselined.
- `list_capped`: a list that grows with its input shows its first `SHOWN` items (2, a GUESS), then `and N more:` with the
  command that prints them all, or the `cat` of a file under `<git common dir>/l7r-lists/` holding them; each item whole, the
  fix commands and escapes in full; the whole list where the cap would not shorten it. A list that is its fix command's own
  argument (the pop-ups' batch refusal) is never capped. No escape.
- `worst_case_held`: each list-growing message is rendered at `MANY` items (40, a GUESS), each as long as the longest seen,
  static-runs' refusal at every crate of the tree, and checked against `budget_by_kind` as a suite's rendering is.
