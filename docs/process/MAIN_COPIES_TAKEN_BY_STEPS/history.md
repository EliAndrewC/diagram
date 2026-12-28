## Main taken by steps (2026-12-18, 489 T84, which built 489 T83 too)

- **Weighed**: ending the conflicts where they are made, at the landing, or where they are met, at the merge (489 T84's plan section, D1,
  which holds both rejections' reasons).
- **Rejected**: landing `develop`'s own commits with a revert of the change put out: the revert would come back with main and take off
  `develop` a change that is fixed on top there.
- **Rejected**: merging main back the moment a batch lands: the lane did so already, and lane-587's taking still stopped, since
  `staging` had moved in the batch's 79 minutes (the lane's log, read by 489 T84).
- **Taken**: `branch_side_kept`, `own_commits_merged`, `one_commit_at_end` and `every_taking_asks`. Of 31 takings that had stopped since
  2026-12-08, 16 held copies, and 13 of those were taken again with no stop.
- **Reopens**: a conflict in a file main's own commits never touched, or a change of main's own missing from `staging` after the steps.
  One such taking is enough, a GUESS.

## What counts as a copy (2026-12-18, 489 T84)

- **Weighed**: a copy known by its patch, or by what a cherry-pick keeps; a change put out read from the lane's `eject` line, or from its
  revert.
- **Rejected**: the patch: one of lane-587's twelve copies differed by a row of a ledger (489 T83's line).
- **Rejected**: the `eject` line: putting out often reverts nothing, as where `develop` already held the change, and that reading left 5
  more takings stopped (489 T84's plan section, D4; `measurements/2026-12-18/489-t84-main-copies/results.md`: 8 of the 16 taken, not 13).
- **Taken**: `copy_known_by_pick` and `reverted_is_no_copy`.
- **Reopens**: a commit taken for a copy that is none.

## A builder's base takes no main (2026-12-19, 494 T83, commit 7df6c9c432)

- **Weighed**: a builder's tree with main merged onto `develop` for its base, by the steps, or started at `develop`'s tip.
- **Rejected**: main merged in: one fix-up on main that did not merge refused every new tree from 13:19Z that day, and no builder needs what
  main holds alone, since `staging` takes it anyway.
- **Taken**: `develop`'s tip, so `every_taking_asks` no longer reaches a builder's base.
- **Reopens**: a builder's base made of main again.

## An ident of its own (2026-12-25, 528 T33, finding 05.24 of `specs/528-undocumented-process-decisions/findings/VALIDATION_STOPS_APART.jsonl`)

- **Weighed**: which decision owns the steps: `UNFINISHED_CARRY_LANDS_NOTHING`, `EJECTED_COMMITS_ONE_REPAIR`, or an ident of its own.
- **Rejected**: `UNFINISHED_CARRY_LANDS_NOTHING`: it says what may not land over a conflict, where this keeps a false conflict from arising
  (528 T33's plan section).
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it says who repairs a change put out, whatever becomes of the rest of its batch. No
  source beyond this entry records that one.
- **Taken**: this ident, each rule as the code has it; no behavior changed. `every_taking_asks` names the callers as they stand: the
  merge of a batch's fix-up into `staging` came since (497 T48).
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - 13 takings of main logged since the steps landed: none held a copy, 7 were taken and 6
    stopped on commits main alone held.
- **Reopens**: a rule of the steps found in the code that this card does not hold.

## One conflict with main, two repairs (2026-12-03 and 2026-12-07, 468 T136, 477 T136; placed by S88)

- **Weighed**: a batch held only for a taking of main's current tip, or for one of any tip.
- **Rejected**: the current tip alone: main moved while an earlier taking stood open, the lane filed r339 beside promotion's r340, and a builder
  spent 13 minutes on what r340's merge had answered (477 T136).
- **Taken**: `one_conflict_one_repair`, here since it is weighed again with `own_commits_merged`, which files the repair.
- **Rejected**: `REPAIR_CLOSED_WITHOUT_BUILD`: its `same_red_kept_once` closes a second repair already filed.
- **Rejected**: `LANE_CARRIED_PAST_A_STICK`: its `stalled_main_owned` begins where this wait goes on too long.
- **Reopens**: a second repair filed for a conflict that a taking had open, or a batch held by a taking that brought nothing.

## A taking that does not verify says the way on (2026-12-28, S1982)

- **Weighed**: a first attempt: a taking of main that did not verify named what failed and no step. To file a repair for it, as a stop on a conflict does,
  or to say that the next step makes it again and what to do where that fails too.
- **Taken**: `unverified_moves_nothing`, which also puts on the card what the code did already.
- **Rejected**: a repair filed: its builder's tree would be given the same rules, which stop on nothing there, so it would hold no conflict
  to resolve.
- **Reopens**: the same end twice running on one tip. None stands in the lane's log to 2026-12-28.
