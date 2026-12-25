A change found red is taken off a shared branch by a commit on top, with what is built on it, or is fixed there

The branch is `staging`, or `develop` for a red of its own; a validation batch's candidate only leaves changes out
(`built_on_leaves_too`).

- `ejected_by_revert`: the change is taken out by one revert commit on the branch's tip, and the branch moves forward onto it. No branch
  is rewritten. A change whose code is out already is not reverted again.
- `record_stays`: the revert takes back code alone. Everything under `specs/` and the review ledger stay as the tip has them, but for two
  things: a record file the red was placed on, which is reverted too, and a task's tick with the arbiter's fix rows it wrote, which
  `TASK_TICK_BRANCH.eject_unticks` takes back.
- `later_work_carried_back`: where the revert stops on lines a later hand-in changed, that hand-in is reverted with it, newest first,
  then carried back onto the new tip. One that does not come back clean is ejected under the same repair.
- `fixed_on_top_instead`: nothing is reverted where `develop` holds the change, or where the revert would touch a file the change never
  touched. One integrate repair is filed, and it fixes the red on top of `staging`. A change `develop` holds is reverted on `develop`
  alone.
- `stopped_revert_repaired`: a revert that stops where no later hand-in explains it moves nothing, and one integrate repair is filed.
- `built_on_leaves_too`: a change held out of a validation batch takes with it each later commit whose pick stops without it, or that
  touches a path it added or a path under a directory it made. The batch's own fix-up stays, without its changes on those paths.

Nothing is refused, so there is no escape.
