While the GM has put research off, no search pass and no research page session starts unasked

The switch is the `research` entry of `docs/settings/switches.json`, `open` or `deferred`; `make switches` shows it.

- `starts_refused`: while it is `deferred`, an Agent dispatch of `research-pass` (a `check-wave` unit too) and a Bash call that runs
  `make page-session` are refused, the refusal naming the switch, its reason and `make research-open`. Instead of a search
  pass, draw the decision as a best guess labeled `UNRESEARCHED`, which `make research-backlog` lists for later; a page session
  waits until the GM turns to research and `make research-open` reopens it.
- `open_is_silent`: while it is `open` nothing is refused. A record with no `research` entry, or a malformed one, reads `open`.
- `missing_record_refused`: where the tree whose record is read (`coordinator_record`) is a tree of this project and holds no
  `switches.json` at all, the same two starts are refused; the file missing from any other tree refuses nothing. Instead, restore
  the file in the tree the refusal names.
- `coordinator_record`: in the develop branch layout, where the tree registry names the coordinator's tree, every session reads
  that tree's record, whichever tree it works in. In the older layout, where the registry names none, a session with a tree of its
  own reads that tree's record, and any other the main checkout's.
- `thrown_with_reason`: `make research-deferred REASON="<the GM's words>"` puts research off and `make research-open REASON="<the GM's
  words>"` reopens it. Each is refused without a reason, with no escape, and commits the change with who and when. Each writes the
  `switches.json` of the tree it is run in, and refuses none: run it in the tree `coordinator_record` names, since a throw in any other
  changes nothing for the sessions that read that one.
- `escape_with_reason`: `RESEARCH_OK="<why>"`, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, lets one start through, by
  `starts_refused` or `missing_record_refused`, and is recorded: in the prompt of a dispatch, in the command of a `make page-session`.
  The bare token is refused. It is for the one search that cannot wait: one the GM asks for. A decision that other
  code builds on, or whose guess is likely to look wrong, is drawn `UNRESEARCHED` like any other.
