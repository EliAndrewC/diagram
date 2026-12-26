While the GM has put research off, no internet search for new sources starts unasked, and other work lands without one

The switch is the `research` entry of `docs/settings/switches.json`, `open` or `deferred`; `make switches` shows it.

- `starts_refused`: while it is `deferred`, an Agent dispatch of `research-pass` (a `check-wave` unit too) and a Bash call that runs
  `make page-session` without `WORK=documentation` are refused, the refusal naming the switch, its reason and `make research-open`.
  Instead of a search pass, draw the decision as a best guess labeled `UNRESEARCHED`, which `make research-backlog` lists for later. A
  page session on the record, its archive or the sources cited there says `WORK=documentation`; one that searches the internet waits.
  `make page-session STOP=<tree>`, which ends a queue, is let through.
- `boxes_answered`: while it is `deferred`, a research box of a `research: physical` task whose search did not run stays unticked and is
  answered `deferred: UNRESEARCHED` on its own line; `make tick` takes that, `BOXES=1` or not. While it is `open`, `make tick`
  refuses the answer, with no escape: run the search and tick the box, or, where the GM defers research, throw the switch first. A
  task ticked on the answer stays good once research reopens.
- `stage_end_lists`: while it is `deferred`, the end of a port stage lists the `UNRESEARCHED` items the stage touched (`make
  research-backlog STAGE=<stage>`) and searches none of them; while it is `open`, it searches them. No tool holds a session to it.
- `tasks_passed_over`: while it is `deferred`, every open task whose `research:` field names `sources`, its own work an internet search
  for new sources, is passed over by the ranking, the runner and the research hand-out, one filed later too, with nothing written for it;
  `make open-tasks`, `make switches` and the status line say how many wait. Reading, checking, citing or rewording what the record or its
  archive holds is documentation and goes on, as do fixes of the research tools. A brief by hand takes one.
- `asked_at_filing`: `make task-add` refuses a filing by hand that does not say `RESEARCH=sources`, `physical` or `rendering`. No escape:
  answer it. A tool's own filing is asked nothing and is written `rendering`.
- `work_ends_at_its_page`: a throw stops nothing at work and names it. A builder hands in, and is not started again where it stops
  short; a page queue ends the page it is on, its continuation too, starts no other and files its tree. A queue of documentation, or one
  begun under the deferral by `RESEARCH_OK`, runs whole.
- `open_is_silent`: while it is `open` the switch refuses nothing. A record with no `research` entry, or a malformed one, reads `open`.
- `waiter_asked`: whatever the switch says, a `research-pass` dispatch that may start is refused where its prompt has no `Blocks:` line in a
  form of `GATE_TIME_ATTRIBUTED.research_waiter_named`. No escape: `Blocks: none` is always open to it.
- `missing_record_refused`: where the tree whose record is read (`coordinator_record`) is a tree of this project and holds no
  `switches.json` at all, the same two starts are refused; the file missing from any other tree refuses nothing. Instead, restore
  the file in the tree the refusal names.
- `coordinator_record`: in the develop branch layout, where the tree registry names the coordinator's tree, every session reads
  that tree's record, whichever tree it works in. In the older layout, where the registry names none, a session with a tree of its
  own reads that tree's record, and any other the main checkout's.
- `thrown_with_reason`: `make research-deferred REASON="<the GM's words>"` puts research off and `make research-open REASON="<the GM's
  words>"` reopens it. Each is refused without a reason, with no escape, and commits the change with who and when. In the
  develop branch layout each is refused, nothing written, in any tree but the one `coordinator_record` names, as are the claims and port
  switches' commands. No escape: run it in the tree the refusal names. In the older layout each writes the tree it is run in.
- `escape_with_reason`: `RESEARCH_OK="<why>"`, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, lets one start through, by
  `starts_refused` or `missing_record_refused`, and is recorded: in the prompt of a dispatch, in the command of a `make page-session`.
  The bare token is refused. It is for the one search that cannot wait: one the GM asks for. A decision that other
  code builds on, or whose guess is likely to look wrong, is drawn `UNRESEARCHED` like any other.
- `follow_up_filed`: a hand-in files a standalone task of the type Research for the `UNRESEARCHED` decisions in the files it changed
  that no open task holds, one task a code file, in its own commit; the feature closes without them. `make research-backlog` names
  each entry's task, or says `[no task]`; `make research-backlog FILE=1` files those. A backlog that cannot be read is said and refuses
  nothing.
