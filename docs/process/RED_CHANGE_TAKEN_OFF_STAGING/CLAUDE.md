A change found red is taken off a shared branch by a commit on top, with what is built on it, or is fixed there

The branch is `staging`, or `develop` where the ejection is asked of `develop` itself; a validation batch's candidate only leaves changes
out (`built_on_leaves_too`).

- `ejected_by_revert`: the change is taken out by one revert commit on the branch's tip, and the branch moves forward onto it. No branch
  is rewritten. Where the branch moves meanwhile, the revert is laid on the new tip as it is, or made again where the move touched its files,
  a feature it changes or its task's tick. A change whose code is out already is not reverted again.
- `record_stays`: the revert takes back code alone. Everything under `specs/` and the review ledger stay as the tip has them, but for two
  things: a record file the red was placed on, which is reverted too, and a task's tick with the arbiter's fix rows it wrote, which
  `TASK_TICK_BRANCH.eject_unticks` takes back.
- `later_work_carried_back`: where the revert stops on lines a later hand-in changed, that hand-in is reverted with it, newest first,
  then carried back onto the new tip. One that does not come back clean is ejected under the same repair.
- `fixed_on_top_instead`: an ejection from `staging` reverts nothing where `develop` holds the change, and none reverts where it would touch
  a file the change never touched. One integrate repair is filed, and it fixes the red on top of `staging`. For a change held for the round
  arbiter the ruling files it, and its builder starts at `staging`'s tip with nothing applied. Only an ejection asked of `develop` itself
  reverts a change that `develop` holds.
- `stopped_revert_repaired`: a revert that stops where no later hand-in explains it moves nothing, and one integrate repair is filed, or
  none where the change is held for the round arbiter, whose ruling files it.
- `come_apart_no_stop`: four kinds of file do not stop a revert, whichever step of the lane makes it, where the two changes in them come apart: a file a tool writes (a
  decision's `refs.json`, the page of make targets), written again after; whole entries added to a decision's history, the change's own
  taken out; an `ident.json`, its lists merged by entry; and a Rust file that differs only by the form of its comments. The list of a
  decision that the revert takes away still stops it.
- `built_on_leaves_too`: a change held out of a validation batch takes with it each later commit whose pick stops without it, or that
  touches a path it added or a path under a directory it made. The batch's own fix-up stays, without its changes on those paths.
- `unverified_moves_nothing`: a revert whose end does not verify, something left unfinished or its parent not the tip, moves no branch, and
  the tree is put back. Instead: nothing, since the runner's next step makes it again (`make lane-start` where the runner stopped); where it
  ends so twice, file the fault with its words (`make task-add BUGFIX="showstopper <day>"`).

Nothing else is refused, and there is no escape.
