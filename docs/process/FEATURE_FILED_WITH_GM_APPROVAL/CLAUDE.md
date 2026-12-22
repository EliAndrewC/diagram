A feature is filed, or landed open again, only with the GM's approval in his own words.

- `approval_quoted`: a `git add` or `git commit` that would stage a new feature's `spec.md` is refused unless the file holds
  `**Approved**: the GM, YYYY-MM-DD, "<his words, verbatim>"`, the quote three words or more and in a message he wrote in this session.
  Ask him, then write the line in a command of its own before the `git add`.
- `new_features_only`: new means numbered 377 or above and not held already; an edit, a rename, a renumber or a merge's other side passes.
- `asked_is_approved`: a feature he asked to be filed needs no second asking; a request gm-assistant filed for him quotes his
  standing words, which the refusal prints.
- `overflow_line`: the successor of a full feature carries `**Approved**: overflow of <its number> (the GM, 2026-12-18)` instead.
- `landed_open`: a session's `sync-with-main.sh done` or `push` that lands a closed feature open is refused. Finish the work and close
  it again, or add his approval.
- `hidden_task`: so is one that adds an unticked task under a status line that says closed. Do the task and tick it, or add his approval.
- `form_at_push`: the spec lint refuses a push that brings in a feature numbered 377 or above whose `spec.md` has no well-formed
  line, or that takes the line out of one already on main.
- `subject_judged`: `spec-fidelity` rules whether the words approve this feature.
- `proposed_last`: found work is proposed in the turn's final message, reopening the feature it came from before a new number.

No rule has an escape: the GM's approval is the way through.
