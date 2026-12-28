A lane repair's builder starts in a tree that holds what is to be mended, whatever brief held the tree before

- `change_applied_at_staging`: the tree stands at `staging`'s tip with each change of the repair applied there, in order and uncommitted.
  For a repair of a merge, main is merged in uncommitted; for one that is to take a change out, the change is reverted uncommitted. This
  holds while work lands through `staging`. A batch's fix-up starts at its batch instead.
- `conflict_handed_out`: a change that no longer applies cleanly is no refusal. What the carry's rules can settle (listed at the head
  of `rust/gate/crates/land_carry/src/carry.rs`: task lists, plan sections, lines both sides only added) is settled, and the rest
  is left unmerged and named for the builder, with each later change that could not be applied over it. Only an apply or a tool that
  fails outright refuses the handout, and then the tree is put back.
- `plain_hold_handed_out_again`: where a brief that named no repair already holds a tree for the task, and nothing was done in it, that tree
  is released and one is handed out as the repair's. Where it holds work - an uncommitted change, or a commit past where it
  started - the take is refused and the tree is left untouched. `taken_up_in_place` keeps the tree instead.
- `grown_for_joined_change`: where the tree is held for some of the repair's tasks and a later change has joined it, a brief of the whole
  repair keeps the tree and extends its hold. The tree moves to `staging`'s tip, the work in it is carried there uncommitted, and the
  joined change is applied after it. A tree with an unmerged path is refused and left untouched.
- `taken_up_in_place`: a task's repair keeps the tree that a builder from the run list was briefed into on the task, with work in it or none.
  While that builder works there, its own brief of the repair alone does; once the runner has logged its end, any brief of the repair does,
  and the repair is offered. The tree moves to `staging`'s tip, the work is carried there uncommitted, and the repair's change is
  applied after it. Not so for a repair that merges or reverts, nor over a commit of the builder's own.
  A brief killed while it carries the work, here or for `grown_for_joined_change`, loses none of it: asked again, it puts the tree back as it
  stood and starts over.
- `told_at_next_call`: where the run list's builder is at work on a task as its repair is filed, that builder's next Bash call says so,
  once, with the brief to run, and no second builder is started. A repair that merges or reverts goes to the session, as before. Until
  that builder takes the repair up or ends, the watchdog reads the repair as waiting, not as in work.

No escape. Instead, where an apply or a tool failed outright: mend what the refusal names, then brief the repair again. For
`plain_hold_handed_out_again`, a hold that carries work: hand it in with `make builder-done`, or let it go with `make builder-tree-release`, then
brief the repair again. For an unmerged path: resolve it and `git add` it, or hand in, then brief again.
