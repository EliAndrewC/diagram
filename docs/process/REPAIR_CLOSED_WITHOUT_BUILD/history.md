## A close without a build, on two tests (2026-11-29, 464 T97)

- **Weighed**: evidence by the change's patch alone, by applying the change again, or by the patch and the share of its lines standing.
- **Rejected**: the patch alone: each of the seven live ejected changes passed it, reverted or not.
- **Rejected**: applying it again: all seven conflicted with later work, even where restored (the opening comment of `moot.rs` in 464 T97's
  commit, 12cc71dafa).
- **Taken**: `change_stands`, its share 0.75, a GUESS between the two shares 464 T97 counted (`measurements.jsonl`).
- **Reopens**: a repair closed as standing whose change is ejected again, or one refused though its change stands whole.

## What the patch does not show (2026-11-30, 464 T114 and 462 T624)

- **Weighed**: passing a repair of main on main holding the commit it names, and a change with no added line on its patch; and counting
  as missing each line not found word for word.
- **Rejected**: both passes: a repair of main could be closed the moment it was filed, and a reverted deletion too.
- **Rejected**: the word-for-word count: 34 of one change's 51 lines were found though all stood, 17 of them reworded.
- **Taken**: the reworded, record and deletion halves of `change_stands`; and for a repair of main `main_repairs_apart`, or for a red merge
  a green run since the filing, now `red_since_passed` (464 T114).
- **Reopens**: as the entry above.

## A ruling that asks only the resubmission (2026-12-01, 468 T52)

- **Weighed**: every arbiter's repair refused, or one closed on its change where the ruling asks no work of it.
- **Rejected**: all refused: a repair ruled to need no repair headed every pick, and each other brief needed an escape.
- **Taken**: the line `ruled_work_done` draws between the two.
- **Reopens**: a ruling asking no work refused for its wording.

## Ended batches, and `staging` (2026-12-02, 468 T62 and 468 T53)

- **Weighed**: a fix-up closed by its hand-in alone, or by its batch's end too; and evidence read from main alone, or from `staging` too.
- **Rejected**: the hand-in alone: a superseded batch's fix-up, its commit carried already, could not be closed.
- **Rejected**: main alone: a change put back on `staging` stayed open until promotion and landing had both run.
- **Taken**: `fixup_ends_with_batch`, and `staging` in `change_stands`.
- **Reopens**: a change closed as standing on `staging` that never reached main.

## A red that passed (2026-12-02, 470 T71; 2026-12-07, 477 T135; 2026-12-23, 501 T72)

- **Weighed**: such a repair held until main has the red merge, or closed by a later green run; then a full run asked, or the red tests alone.
- **Rejected**: waiting for main: one repair held a tree in reserve after its red had passed, and another task was refused for memory.
- **Rejected**: a full run alone: 16 of 102 single repairs since 2026-12-14 ended with nothing to build, 443 minutes in all.
- **Taken**: `red_since_passed`.
- **Reopens**: a red closed so that the next snapshot meets again.

## The lane closes what needs no decision (2026-12-02, 468 T77; 2026-12-03, 468 T141; 2026-12-07, 477 T115)

- **Weighed**: each close left to the session, or the plain ones made by the lane.
- **Rejected**: left to the session: each woke it, and one repair stood about two hours after main held its change, the batch behind
  it waiting. Three repairs of one failure were filed, and one was built by hand for nothing.
- **Taken**: `lane_closes_plain_cases` and `same_red_kept_once`.
- **Reopens**: a repair the lane closed that still had something to build.

## A reading the arbiter makes (2026-12-08, 477 T166; 2026-12-14, 477 T532; 2026-12-16, 477 T653)

- **Weighed**: a repair with no matching patch closed on the session's reason, or on the round arbiter's ruling; and the work of a ruling shown
  by a hand-in, or by a commit that cites the ruling too.
- **Rejected**: the session's reason naming the commits (477 T531, withdrawn): the ruling covers the case.
- **Rejected**: a hand-in alone: work the session applied to `staging` on the arbiter's word is none, and promotion stood
  still for about two hours.
- **Taken**: `arbiter_ruled_moot` and `ruled_work_done`.
- **Reopens**: a repair closed on a ruling about something else.

## An ident of its own (2026-12-25, 528 T39)

- **Weighed**: which decision owns the close, which cited none: `DEPENDENT_WAITS_FOR_REPAIR`, `EJECTED_COMMITS_ONE_REPAIR`,
  `UNFINISHED_CARRY_LANDS_NOTHING`, or an ident of its own.
- **Rejected**: `DEPENDENT_WAITS_FOR_REPAIR`: it says what waits on a repair, and only uses the answer; what counts as evidence would not be
  weighed again with it. The close by change, `C=`, stays there.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it says which repair takes a change, not when one is over.
- **Rejected**: `UNFINISHED_CARRY_LANDS_NOTHING`: it holds a carry that stopped, where here nothing is carried.
- **Taken**: this ident, each rule as the code has it; no behavior changed. Where a repair's tree stands is `REPAIR_TREE_AT_ITS_REF`.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-20-38Z/` - 198 of 714 repairs closed without a build from 2026-11-30 to 2026-12-24, 117 of them
    fix-ups whose batch had ended and 60 on their change standing; none of those 60 changes was ejected again afterwards.
- **Reopens**: a way to close a repair found in the code that this card does not hold.

## An ended batch's fix-up tree (2026-12-17, 477 T636; placed by S88)

- **Weighed**: the tree left to the session to release, or freed by the command that ends the batch.
- **Rejected**: the session: lane-551's stood held about 40 minutes with no builder in it while repairs waited (477 T636).
- **Taken**: `ended_fixup_tree_freed`, here and not in `BUILDER_TREES_FROM_POOL`, which says where trees come from and which are dropped: the
  tree goes because its repair is closed, so it is weighed with `fixup_ends_with_batch`.
- **Reopens**: work lost with a tree freed so, or a tree still held after its batch ended with no reason said.

## A fix-up's commit that git could not keep (2026-12-26, S1249)

- **Weighed**: a failed write of the kept ref said on the batch's `owed` line, or the batch held open until the ref is written.
- **Rejected**: holding the batch: every change in it would wait on one ref that a command by hand writes.
- **Taken**: `fixup_ends_with_batch` as it stood. The line names each ref not written, git's reason and the command that keeps the commit.
- **Reopens**: a fix-up's commit lost after a line said its ref was not written.
