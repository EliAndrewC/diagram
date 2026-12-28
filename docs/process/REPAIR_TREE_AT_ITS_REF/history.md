## The change and its fix in one tree (2026-11-30, 464 T139)

- **Weighed**: a repair's tree at `develop`'s tip like any other, or at `staging`'s with the ejected change applied.
- **Rejected**: `develop`'s tip: one repair's tree held the change committed, so its hand-in carried the fix alone, which did not build on
  `staging`, and the change was applied by hand.
- **Taken**: `change_applied_at_staging`. An apply that fails outright refuses the handout, which the commit calls the easier way
  (da2dd28a4a).
- **Reopens**: a repair handed in without the change it mends.

## The repairs that start another way (2026-11-28 and 2026-11-29, 461 T155, 464 T03)

- **Weighed**: no source records another start weighed for any of the three.
- **Taken**: in `change_applied_at_staging`, main merged in uncommitted for a repair of a merge, and the change reverted uncommitted for one
  that takes a change out (464 T03), each with its conflict left in the tree; and a batch's fix-up at its batch (461 T155).
- **Reopens**: a repair of one of these kinds whose builder had to move the tree by hand before starting.

## A conflict is the builder's (2026-12-02, 468 T51)

- **Weighed**: a handout refused where the change conflicts, or made with the conflict in the tree.
- **Rejected**: refused: a repair that conflicted in a plan, a task list and one test could not be briefed at all, though the
  carry's rules settled the first two.
- **Taken**: `conflict_handed_out`.
- **Reopens**: a repair refused a tree for a conflict.

## A change that joins once the tree is held (2026-12-05, 468 T201)

- **Weighed**: the brief of the grown repair refused, as any brief of more tasks than the tree is held for; the joined change applied to the
  tree where it stands; or the tree moved to `staging`'s tip with its work.
- **Rejected**: refused: the joined task waited for a new builder after the running one had handed in.
- **Rejected**: applied where it stands: a change thrown out by the same promotion was still committed in the tree, so applying it did nothing.
- **Taken**: `grown_for_joined_change`. 468 T211 added that tasks handed in before the growth stay so.
- **Reopens**: a joined change missing from its repair's hand-in, or work lost as a tree was grown.

## A tree a plain brief took first (2026-12-13, 477 T491)

- **Weighed**: the held tree handed back, released and handed out again, or moved to `staging` with its work in it.
- **Rejected**: handed back: a repair's builder found the tree at `develop`'s tip with nothing applied and moved it by hand. The task's line
  holds the symptom alone; its plan section found the cause in the pool's log, a plain brief's hold taken three minutes earlier.
- **Rejected**: moved with its work: the work is its builder's, and would be moved under them.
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

## Which decision owns a grown tree (2026-12-25, 528 T107)

- **Weighed**: this one, `EJECTED_COMMITS_ONE_REPAIR`, `BUILDER_TREES_FROM_POOL` and `UNCOMMITTED_WORK_NOT_DISCARDED`.
- **Taken**: this one, by the same rule at a later moment: the tree stands at `staging` with every change of the repair in it. No behavior
  changed.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it says that a change joins the repair, and would stand unchanged if the tree were handed out
  anew.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says where a tree comes from and when it is freed, not what a repair's tree holds.
- **Rejected**: `UNCOMMITTED_WORK_NOT_DISCARDED`: it refuses commands that lose work, which is one reason among several here.
- **Reopens**: a tree grown for something other than a repair.

## A builder whose task is thrown out while it works (2026-12-26, S1887)

- **Weighed**: that builder refused, its work left for a second one; its tree released and handed out again, as for any plain hold; or the
  tree kept, with its work moved to `staging` beside the change.
- **Rejected**: refused: 529 T01's builder had finished and been reviewed when its repair r729 was filed. The refusal it met told it to brief
  the repair on its tree, and the brief refused that as well, so the work waited for a second builder.
- **Rejected**: released: a tree with a living builder is handed to nobody, so the builder would get another one.
- **Taken**: `taken_up_in_place`, by the way `grown_for_joined_change` already carries work. The builder is known by its process, which runs under
  the one the runner's launch record names for the tree. A merge or a revert is left out, since neither is made over a builder's work.
- **Taken**: the work is kept under a ref of the tree until the carry has ended. Before, a brief killed between the move to `staging` and
  the work's return left the tree without it, and the next brief carried nothing. Found by reading the code for the question lists.
- **Reopens**: work or the change missing from a hand-in made this way.

## A builder that ended with its task thrown out (2026-12-26, S1895)

- **Weighed**: the repair waiting until someone frees the tree; the runner freeing the tree itself; or the repair taking the tree up, as a
  living builder's own brief does.
- **Rejected**: waiting: 529 T01's builder ended at 07:52Z with its work finished, and repair r729 had no builder until the tree was released
  by hand at 07:56Z. The repair's offer and its brief both read the tree as another builder's.
- **Rejected**: freed by the runner: the work would be set aside, and the next builder would have to find it.
- **Taken**: `taken_up_in_place` holds after the builder's end as well. The end is the one the runner logs, so a tree the session briefed by hand
  is still the session's.
- **Reopens**: a repair that took a tree with a builder still at work in it, or work missing from a hand-in made this way.

## The list of changes still to apply lasts one hold (2026-12-26, S1207)

- **Weighed**: a first attempt at a bug read in the code. The tree's rest file (`rust/gate/crates/task_tree/src/dones/rest.rs`) names the
  changes that a conflict stopped. It could be cleared by each kind of handout, at a tree's release, or once at the start of every handout.
- **Rejected**: each kind of handout: only the one that builds on done commits did it, and a repair's was forgotten, so its hand-in could be
  refused over a change of the tree's last task.
- **Rejected**: at the release: a tree freed by hand and held again by its own tasks still owes what the file names.
- **Rejected**: cleared as a repair's tree is grown: the file there is the same hold's. A growth that stopped in conflict wrote over it, which
  lost its changes; it now adds to it.
- **Taken**: cleared once, before a handout applies anything. Work kept from a task that was turned back or that waits keeps the list with it, and
  its next tree names those changes again.
- **Reopens**: a hand-in refused over a change its own hold never named, or one that lacks a change its rest named.

## A grown tree's start is recorded again (2026-12-27, S1772)

- **Weighed**: a fault the tests showed once the setting `hand-in-ref` went and they ran on task branches. As a tree grew
  (`grown_for_joined_change`) the registry dropped the start it had recorded for the old hold, so the new task branch, made where the tree
  now stands, read as a done commit waiting on its carry, and a hand-in of part of the hold could be refused.
- **Rejected**: the hand-in taught to pass over such a branch: a release and the next handout ask for the recorded start too.
- **Taken**: the start recorded again at the commit the tree was moved to, whatever brief had held it.
- **Reopens**: a grown hold's hand-in refused over its own task branch.

## A builder at work is told of its task's repair (2026-12-28, S1884)

- **Weighed**: a further attempt after S1887, S1895, 501 T71, 477 T104 and S2093, not enough because other: the last three each mended one place where a repair
  nobody was on read as in work, a builder's end or a task no tree held, and not a builder on an older brief. The first two let the repair be taken up, by the builder at its refused hand-in or
  by the next one after its end, and neither told the builder. r729 was filed at 07:21Z on 2026-12-26, and its task's builder worked on until
  07:52Z. Three ways to tell it: stopped and started again on the repair, a word at its next Bash call, or its hand-in's refusal alone.
- **Rejected**: stopped and started again, as a joined ejection's builder is: that one works on the repair already, while this one's reading of its
  task would be lost.
- **Rejected**: the refusal alone: changes wait on the repair for as long as the builder still works.
- **Rejected**: the guard asking the lane's log for a repair at each call: two logs parsed at every Bash call of every builder.
- **Taken**: `told_at_next_call`. The path that filed the repair writes a small file, and the guard that prints the memory warning prints it. It names
  the builder's own marker, so a later builder of the same hold never reads it.
- **Taken**: the watchdog reads a repair as in work only where the last brief of its task's tree names it. Read as in work, r729 was a promotion
  held on purpose, and 18 changes waited with nothing said.
- **Reopens**: a builder that is told and works on without the brief, or a word read by a builder it was not written for.
