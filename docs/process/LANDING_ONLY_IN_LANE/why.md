A landing gates the tree it runs in, and a gate is voided by a write to its tree. Run in the coordinator's tree, a landing would hold that
tree still for the whole gate. Run in the lane's, where nothing but the landing writes, it leaves the coordinator free to work. The lane
also takes the hand-ins in order and lands them in batches, so a landing beside it would be a second route onto `main`.

- **`lane_tree_only`: the refusal comes before the landing's first step.** Nothing has been carried, checked or pushed when it is
  refused, so nothing is to be undone. The arguments, `NOTE=` and the feature's directory are read first, and a mistake in them is
  answered as such in any tree. The rule stops at `make land`: `make land-tooling` was left as it was, out of that work's scope, and a
  push by `scripts/sync-with-main.sh done` does not ask this rule either; for the push no source gives a reason. `make land-stop` works
  in any tree, since it stops that tree's own landing.
- **`tree_from_registry`: the tree decides, since a variable is anyone's to set.** The registry is read from the
  repository's common git directory, which every worktree shares, so the answer is the same from each. The paths are compared
  canonical so that a link to the lane's tree is that tree. With no tree held under `lane`, every tree is refused, and the refusal
  names the adoption.
- **`escape_for_lane_failure`: the lane can be the thing that is broken.** Its own fixes then have no route through it. The
  case stops at a fault of the lane. It is not haste, since work the lane can land goes through the lane. Nor is it work the lane never
  received or has already landed, where the lane has not failed. The guard cannot judge that. It reads that a reason is
  given, never whether the reason is this case, so the log is what shows a use for another case.
  Its refusals still offer the escape wherever the lane cannot land the work, wider than the rule: a fault of the code. The escape opens the tree and
  nothing else: a tree with uncommitted changes is still refused, each change named, and the gate still runs.
- **`firings_recorded`: the log is the only check on the escape's reasons.** The lane's landings are left out because they are the
  rule kept, not an exception to it. The thin reason's refusal carries a rule name of its own in the log. The line
  is written where the tree is judged, after the arguments, `NOTE=` and the feature's directory are read, so a mistake in those leaves
  none. Why those refusals go unlogged is unexplained.
- **`tickless_in_lane_alone`: only a batch has a reason to complete nothing.** A batch whose hand-ins all leave their tasks open has work
  to land and no task to name. Outside a batch (`KARO_LANE_BATCH` unset) an empty `T=` is refused with the command's usage: name the
  tasks. With `KARO_LANE_BATCH` set and in another tree, it meets `lane_tree_only`, and with `LAND_HERE_OK` beside it the usage
  refusal again; start the lane instead (`make lane-start`). Why the escape stops short of it, the source says only that such a landing
  is the lane's alone. That last refusal is still logged as an escape, since the log line is written before the empty `T=` is read.
