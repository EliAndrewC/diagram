While the GM has put research off, no search pass and no research page session starts unasked

The switch is the `research` entry of `docs/settings/switches.json`, `open` or `deferred`; `make switches` shows it.

- `starts_refused`: while it is `deferred`, an Agent dispatch of `research-pass` (a `check-wave` unit too) and a Bash call that runs
  `make page-session` are refused. Instead, draw the decision as a best guess labeled `UNRESEARCHED`, which `make research-backlog`
  lists for later.
- `open_is_silent`: while it is `open` nothing is refused. A record with no `research` entry, or a malformed one, reads `open`.
- `missing_record_refused`: where a tree of this project holds no `switches.json` at all, the same two starts are refused. Instead,
  restore the file.
- `coordinator_record`: the record read is the coordinator's tree's, whichever tree the call comes from.
- `thrown_with_reason`: `make research-deferred REASON="<the GM's words>"` puts research off and `make research-open
  REASON="<the GM's words>"` reopens it. Each is refused without a reason, and commits the change with who and when.
- `escape_with_reason`: `RESEARCH_OK="<why>"`, two words or more, lets one start through, by `starts_refused` or
  `missing_record_refused`, and is recorded: in the prompt of a dispatch, in the command of a `make page-session`. The bare token
  is refused. It is for the one search that cannot wait: one the GM asks for, or one a decision needs that other code builds on.
