Every pass of a check owes a measured row in the review ledger, so how often the checks pay off can be read

- `return_logged`: each return of a check (`CHECKS`, `rust/guard/shared/records/src/ledger.rs`) is logged with its cost in `<git
  common dir>/check-passes.jsonl`: a resumed agent's every return, the same return seen twice once.
- `row_answers_pass`: a pass is answered by a measured row (`.tooling/logs/review-ledger/`) of its check carrying its wall and
  tokens cells; one row answers one pass.
- `row_from_reply`: `make ledger-owed WRITE="<where you recorded what you did>"` writes the rows from the agents' replies, `SUBJECT=`
  or `AGENT=` only the passes named, whichever session ran them, `BEFORE=<day>` every session's of before that day. A recorded plan review's row is written by its hand-in, `make file-staged`
  or `make land-tooling`, never by `WRITE=`.
- `no_ledger_no_write`: a run that finds passes owed and no ledger where it looks writes and lists nothing, and says so. A hand-in then
  goes through without its rows, which its landing writes.
- `row_complete`: a commit staging a measured row short of its check, class, author-missed or cost cell is refused,
  and so is one staging the ledger while a month file of it cannot be read, that file named: `LEDGER_LINT_OK="<reason>"` in the
  command, for a row that cannot carry a cell or a file that must be committed unread.
- `commit_told`: a commit is told in one line how many passes have no row and the command that lists them; never refused for it.
- `notice_once_unchanged`: a session, and each agent in it, is told that line once while the count is unchanged.
- `slow_listing_told_late`: a commit waits one second at most (`WAIT`, a GUESS) for that list. A slower one runs on by itself, and its
  words are what every commit in any tree is told for the next hour (`KEPT_FOR`, a GUESS), no second list started meanwhile.
- `push_refuses`: a push that is not the lane's is refused until each pass has its row, and the session's
  `make file-staged MSG=` until each pass no open task owns, older than a day (`FILING_WAIT_DAYS`, a GUESS), has its own: `LEDGER_ROWS_OK="<reason>"` in the environment, for passes
  whose rows another tree is to write, or nobody can. A landing's first pass and a hand-in ask with no escape.
- `own_tasks_only`: a lane batch, its push too, and a hand-in are each refused on their own tasks' passes alone; any other
  landing also on every pass no other open task owns. A hand-in writes the rows of its own tasks' passes, a feature's also of those
  traced to the feature that no other open task owns. The rest is `push_refuses`'s to ask.
- `staging_row_counts`: a landing, a lane batch or the session's filing also takes a row standing on `staging`.
- `row_never_a_task_state`: a row is the history of a pass that ran, and no code takes it for a task's state. Each Rust source that reads
  the ledger is listed in `rust/gate/crates/checks/ledger-readers.jsonl` with what it reads the rows for. A push is refused for an unlisted
  reader, or a listed one that reads it no more, among the files it changes. No escape: list it, or change a reader that takes a row so.
- `state_read_chunk`: the Bash hooks read the check state 64 KiB at a time (`CHUNK`, a GUESS).
