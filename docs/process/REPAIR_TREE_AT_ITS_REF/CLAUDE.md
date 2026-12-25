A lane repair's builder starts in a tree that holds what is to be mended, whatever brief held the tree before

- `change_applied_at_staging`: the tree stands at `staging`'s tip with each change of the repair applied there, in order and uncommitted.
  For a repair of a merge, main is merged in uncommitted; for one that is to take a change out, the change is reverted uncommitted. This
  holds while work lands through `staging`. A batch's fix-up starts at its batch instead.
- `conflict_handed_out`: a change that no longer applies cleanly is no refusal. What the carry's rules can settle is settled, and the rest
  is left unmerged and named for the builder, with each later change that could not be applied over it. Only an apply or a tool that
  fails outright refuses the handout, and then the tree is put back.
- `plain_hold_handed_out_again`: where a brief that named no repair already holds a tree for the task, and nothing was done in it, that tree
  is released and one is handed out as the repair's. Where it holds work - an uncommitted change, or a commit past where it
  started - the take is refused and the tree is left untouched.

No escape. Instead, for the refusal: hand the work in with `make builder-done`, or let it go with `make builder-tree-release`, then brief
the repair again.
