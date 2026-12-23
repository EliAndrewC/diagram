Every pass of a check owes a measured row in the review ledger, so how often the checks pay off can be read

- `return_logged`: each return of a check (`CHECKS`, `rust/guard/shared/records/src/ledger.rs`) is logged with its cost in `<git
  common dir>/check-passes.jsonl`: a resumed agent's every return, the same return seen twice once.
- `row_answers_pass`: a pass is answered by a measured row (`docs/records/review-ledger/`) of its check carrying its wall and
  tokens cells; one row answers one pass.
- `row_from_reply`: `make ledger-owed WRITE="<where you recorded what you did>"` writes the rows from the agents' replies, `SUBJECT=`
  or `AGENT=` only the passes named. A recorded plan review's row is written by its hand-in, `make file-staged`
  or `make land-tooling`, never by `WRITE=`.
- `row_complete`: a commit staging a measured row short of its check, class, author-missed or cost cell is refused:
  `LEDGER_LINT_OK="<reason>"` in the command, for a row that cannot carry a cell.
- `commit_told`: a commit is told how many passes have no row, with the first; never refused for it.
- `push_refuses`: a push is refused until each pass has its row: `LEDGER_ROWS_OK="<reason>"` in the push's environment, for passes
  that must land without theirs. A landing's first pass and a hand-in ask the same, with no escape.
- `own_tasks_only`: a lane batch and a hand-in are each refused on their own tasks' passes, where the row can be written; any
  other landing also on every pass no other open task owns. No pass is let off by it: `push_refuses` holds a push until
  each has its row.
- `staging_row_counts`: a landing or a lane batch also takes a row standing on `staging`.
- `state_read_chunk`: the Bash hooks read the check state 64 KiB at a time (`CHUNK`, a GUESS).
