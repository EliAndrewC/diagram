## 2026-11-28: one route to land, refused elsewhere (461 T29)

- **Weighed**: where a landing may run once the lane lands batches in a tree of its own, and what tells the lane's landing from another
  (461 plan D10, D11 and T29's section; the spec's FR-001 and FR-003).
- **Taken**: `lane_tree_only`, with `tree_from_registry` to tell the lane's landing, `escape_for_lane_failure` for the lane's own
  failure and `firings_recorded`. It was put off until the lane had carried real landings, since refusing earlier would have left no
  route at all (D11).
- **Rejected**: `L7R_LANE_BATCH` or `L7R_LAND_ALONE` as the sign of a lane landing. Both are plain exports, so either would be an
  unrecorded escape (T29's section).
- **Rejected**: landing from the coordinator's tree still, with its gate made to overlook the writes it never reads, or the landing to
  commit them as its own (options (A) and (B) of 451 T405). Neither is needed when nothing but the landing writes in the gated tree
  (D10).
- **Reopens**: the trigger of `ident.json`.
- **Measurements**: none of its own.

## 2026-11-29: a dirty tree under the escape is refused, not landed apart (461 T30)

- **Weighed**: a landing let through from a tree with uncommitted work, which until then went through a second route that
  set the work apart and landed from the landing worktree (461 plan D11; T29's section put this off to T30).
- **Taken**: that route retired, so `escape_for_lane_failure` opens the tree and the landing's first pass refuses the uncommitted
  changes, naming each, as it already did in the lane's tree.
- **Rejected**: refusing the dirty tree a task earlier, with `lane_tree_only`: it would have retired the second route before its own
  task (T29's section).
- **Reopens**: a use of the escape refused for changes that its own landing did not write.
- **Measurements**: none of its own.

## 2026-11-30: a batch that completes nothing lands with an empty T= (461 T262)

- **Weighed**: a lane batch whose every hand-in leaves its task open. `make land` refused an empty `T=`, so the lane named the tasks
  all the same and they were ticked (461 T262's line).
- **Taken**: `tickless_in_lane_alone`: `make land` takes the empty `T=` from a lane batch in the lane's tree, so the lane runs one
  landing command whatever its hand-ins complete.
- **Rejected**: the lane skipping the tick step by itself: the landing's gate, claims and push would no longer be one path (the
  decisions of commit 818424ec1b).
- **Rejected**: letting `LAND_HERE_OK` open it too: such a landing is the lane's alone (the same commit).
- **Reopens**: a landing by hand, for a failure of the lane, whose work completes no task.
- **Measurements**: none of its own.

## 2026-12-22: the escape measured over its first 25 days

- **Weighed**: whether `escape_for_lane_failure` is still an exception, and whether its uses are the case it is for.
- **Taken**: the rule stands as it is. Two of the seven occasions were the lane's own failure, both fixes of the lane itself (461 T104
  with five more, and 461 T125, which the hand-in could not take). Five were another case, and the escape has not been used since
  2026-12-09. 500 T95 counted them again: the first count gave five of seven, reading the case as any work the lane could not land,
  which no ruling had made it.
- **Rejected**: a guard that judges the reason given, though five of seven were outside the case: two for speed (462 T563 and 461 T101),
  two for work that had already landed (464 T158 and 477 T01) and one for work never handed in (463 T144).
- **Reopens**: the trigger of `ident.json`.
- **Measurements**:
  - 2026-12-22T05-27-23Z: 25 firings, 4 refusals and 21 uses of the escape on 7 occasions, against 2,635 tasks landed;
    none in the span of the last 50 landed tasks.

## Where the code and the text disagreed at the close-out (500 T59, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `route.rs` (500 T77): the header comment gives the lane's tree as `<clone>-land` where CLAUDE.md says `TREE=<checkout>/.worktrees/land`. `rule` in `route.rs` (500 T77): with no lane tree adopted the refusal prints `make builder-tree-adopt TREE=<clone>-land` where CLAUDE.md's Instead says `make builder-tree-adopt TREE=<checkout>/.worktrees/land`.
- **Taken**: the text stands and the code is to follow, filed as 500 T77.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session following the refusal is sent to adopt the wrong path as the lane's tree.
- **Reopens**: the lane's tree is moved out of `<checkout>/.worktrees/`.

## 2026-12-22: the refusals' words for the escape's case (500 T95)

- **Weighed**: `make land`'s refusals, which offer `LAND_HERE_OK` wherever the lane cannot land the work, against the case 461 T29 decided
  (461 plan D11: "for the lane's own failure").
- **Taken**: `escape_for_lane_failure` keeps the case as decided, and the code is to follow, filed as 501 T95.
- **Rejected**: the case widened to the refusals' words: no ruling or task did so, and it would pass work never handed in and work that has
  already landed, where the lane has not failed.
- **Reopens**: a ruling that gives the escape another case.
- **Measurements**: none of its own; the uses are counted in the entry of the escape's first 25 days.

## 2026-12-26: a refused landing of no task is no use of the escape (S1058)

- **Weighed**: a lane batch's empty `T=` tried outside the lane's tree with `LAND_HERE_OK`. It was refused, but only after the guard log
  had taken the line of a use of the escape, so the count of uses would have held a landing that never ran (found by 500 T59).
  None is in the count of 2026-12-22: each of its 21 uses names a task.
- **Taken**: `tickless_in_lane_alone` is judged before the escape is read. The refusal has a line of its own in the guard log,
  `tickless-outside-the-lane`, and its text no longer offers the escape. The refusals now name the lane's tree as the layout places it.
- **Rejected**: the escape's line written later, by the landing itself: the log's writes would stand in two places, for one case.
- **Reopens**: a ruling that lets the escape open a landing of no task.
- **Measurements**: none of its own.
