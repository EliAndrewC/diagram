While the GM has put research off, no search pass or research page session starts unasked, and work lands without one

The switch is the `research` entry of `docs/settings/switches.json`, `open` or `deferred`; `make switches` shows it.

- `starts_refused`: while it is `deferred`, an Agent dispatch of `research-pass` (a `check-wave` unit too) and a Bash call that runs
  `make page-session` are refused, the refusal naming the switch, its reason and `make research-open`. Instead of a search
  pass, draw the decision as a best guess labeled `UNRESEARCHED`, which `make research-backlog` lists for later; a page session
  waits until the GM turns to research and `make research-open` reopens it.
- `boxes_answered`: while it is `deferred`, a research box of a `research: physical` task whose search did not run stays unticked and is
  answered `deferred: UNRESEARCHED` on its own line; `make tick` takes that, `BOXES=1` or not. While it is `open`, `make tick`
  refuses the answer, with no escape: run the search and tick the box, or, where the GM defers research, throw the switch first. A
  task ticked on the answer stays good once research reopens.
- `stage_end_lists`: while it is `deferred`, the end of a port stage lists the `UNRESEARCHED` items the stage touched (`make
  research-backlog STAGE=<stage>`) and searches none of them; while it is `open`, it searches them. No tool holds a session to it.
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
- `follow_up_filed`: a hand-in files a standalone task of the type Research for the `UNRESEARCHED` decisions in the files it changed
  that no open task holds, one task a code file, in its own commit; the feature closes without them. `make research-backlog` names
  each entry's task, or says `[no task]`; `make research-backlog FILE=1` files those. A backlog that cannot be read is said and refuses
  nothing.
