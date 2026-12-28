A red change on a branch everyone works from has to go without costing the work that came after it, or the history others stand on.

- `ejected_by_revert`: the branch is a chain of states that existed, so a search for the red can run any of them, and promotion moves
  `develop` to a commit of `staging` itself and not to a copy. The price is that the failing commit stays in the history of `develop` and
  main, so whatever asks whether a change has landed asks first whether it was ejected. A change whose code is out already leaves nothing to
  revert, and an error for it would stop the lane's runner at each try.
- `record_stays`: every hand-in writes in the same few record files, so a revert of the whole commit stops far more often, and each stop
  takes out a hand-in that failed nothing. The plan section, the reviews and the tasks filed are also still true of the work. A task's
  tick is not, once its work is gone, nor is a row saying that work made the arbiter's fix. A record file the red was placed on is the red
  itself: put back, it would leave the branch red.
- `later_work_carried_back`: a hand-in after the red one is at fault only if it truly rests on the red lines, and laying it on the tip
  again shows which. Its repair is the failing change's, since it has nothing to build on until that one is back.
- `fixed_on_top_instead`: the two cases have one answer and two reasons.
  - What `develop` holds: `staging` without it would take the work off `develop` at the next promotion, so every snapshot is held red
    until a repair puts the change back. `develop` itself is the exception because it holds every change, so the rule would leave it no way
    to take one out. Both callers of the ejection ask it of `staging` today, so no red takes that way.
  - A file the change never touched: the hand-ins stacked on the revert bring their own files with them, so ejecting one small change
    can take out the work of many. The line is the change's own files because an ejection once reverted 90 files of other work. Record
    files are put back before this is asked.
- `stopped_revert_repaired`: undoing it takes judgment a tool does not have. The repair names the paths that stopped.
- `come_apart_no_stop`: every change to our process writes its decision's list, history and `ident.json`, so two such changes of one
  decision met there though neither touched the other's words, and the later one's own files then refused the revert.
  - What a tool writes is no one's work. The one exception is a decision the revert takes away: a later hand-in that changed the list of
    its citations rests on it.
  - An entry is taken out only where it stands once, unedited, with nothing written on under it, since otherwise words of another's
    would go or be left under the wrong heading.
  - A difference in the form of comments is of the same kind: a sweep of that form touched nearly every file.
- `built_on_leaves_too`: a pick that goes through does not prove a commit stands without the held change. Git makes a missing directory
  for an added file, and follows a moved file back to its old path, so a crate's directory can be left with no `Cargo.toml`. Cargo then
  refuses the whole workspace, a red that names no change to take out.
  - The fix-up mends the whole batch, so it is taken piece by piece, those paths left out. Why it is not dropped whole is unexplained, no
    source giving a reason. One that cannot be taken so is dropped and its review voided.
  - It covers a validation batch. On `staging` the revert's own stops say what is built on the change (`later_work_carried_back`); why
    the paths are not read there too is unexplained, no source giving a reason.
- `unverified_moves_nothing`: the tree is the tool's own and is brought clean before each step, so what another writer left in it is gone by
  the next one. The same end twice is no writer's doing but a fault of the tool, and no command of its reader's gets past that.
