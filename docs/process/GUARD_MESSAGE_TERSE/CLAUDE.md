A guard message keeps within its kind's length budget; a list in one shows a few items and the command for the rest

- `budget_by_kind`: a notice a guard suite renders is held to `NOTICE_BUDGET` (900 characters, a GUESS), a refusal or a block
  to `REFUSE_BUDGET` (1,800, a GUESS). Past it, `make guard-messages` and the full `make hooks-test` are red naming the
  message, its key, length and budget and the fix: cut it, its fix command and escape kept whole, and have `message-check`
  review it. Escape, for a wording whose every word `message-check` ruled NEEDED: `make guard-messages KEY=<key>
  VERDICT=PASS BY="<agent>" OVER="<its reason>"`. A wording past its budget is never baselined.
- `list_capped`: in a message a hook gives a session, or a gate report it quotes, a list that grows with its input shows its
  first `SHOWN` items (2, a GUESS; one in two notices, why.md's), then `and N more:` with the command that prints them all,
  or the `cat` of a file under `<git common dir>/l7r-lists/` holding them; each item whole; the whole list where the cap would not shorten it or the file cannot be written. A list that is its fix command's
  own argument (the pop-ups' batch refusal) is never capped. A command a session runs by hand prints every item. No escape.
- `worst_case_held`: each list-growing message is rendered at `MANY` items (40, a GUESS), each as long as the longest seen,
  static-runs' refusal at every crate of the tree, and checked against `budget_by_kind` as a suite's rendering is; past its
  budget, cut its head or items, or take `budget_by_kind`'s escape where every word is needed.
