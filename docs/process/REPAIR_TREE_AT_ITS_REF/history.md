## The change and its fix in one tree (2026-11-30, 464 T139)

- **Weighed**: a repair's tree at `develop`'s tip like any other, or at `staging`'s with the ejected change applied.
- **Rejected**: `develop`'s tip: one repair's tree held the change committed, so its hand-in carried the fix alone, which did not build on
  `staging`, and the change was applied by hand.
- **Taken**: `change_applied_at_staging`.
- **Reopens**: a repair handed in without the change it mends.

## A conflict is the builder's (2026-12-02, 468 T51)

- **Weighed**: a handout refused where the change conflicts, or made with the conflict in the tree.
- **Rejected**: refused: a repair that conflicted in a plan, a task list and one test could not be briefed at all, though the
  carry's rules settled the first two.
- **Taken**: `conflict_handed_out`.
- **Reopens**: a repair refused a tree for a conflict.

## A tree a plain brief took first (2026-12-13, 477 T491)

- **Weighed**: the held tree handed back, released and handed out again, or moved to `staging` with its work in it.
- **Rejected**: handed back: a repair's builder found the tree at `develop`'s tip with nothing applied and moved it by hand.
- **Rejected**: moved with its work: `why.md` says whose that work is.
- **Taken**: `plain_hold_handed_out_again`.
- **Reopens**: a repair's builder starting in a tree without the change, or work lost to a release.

## An ident of its own (2026-12-25, 528 T39)

- **Weighed**: which decision owns where a repair's tree stands: `BUILDER_TREES_FROM_POOL`, `WORK_COMPARED_WITH_DEVELOP`,
  `UNCOMMITTED_WORK_NOT_DISCARDED`, `REPAIR_CLOSED_WITHOUT_BUILD`, or an ident of its own.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says that a tree comes from the pool, for its warm cache, not where the tree starts.
- **Rejected**: `WORK_COMPARED_WITH_DEVELOP`: its start on `staging` is for a task that needs what `develop` lacks; a repair starts there
  because the change was taken out there.
- **Rejected**: `UNCOMMITTED_WORK_NOT_DISCARDED`: it refuses git commands that lose work. Not losing it is one reason among
  several here.
- **Rejected**: `REPAIR_CLOSED_WITHOUT_BUILD`: it is about a repair that needs no tree.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-21-08Z/` - 255 briefs of 210 repairs since 2026-12-13, 3 of them over a plain hold that was released
    and handed out again.
- **Reopens**: a rule about what a repair's tree holds found in the code that this card does not hold.
