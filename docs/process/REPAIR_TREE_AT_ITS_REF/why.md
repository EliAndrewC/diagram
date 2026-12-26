A repair's hand-in lands on `staging`, where the ejected change stands reverted. What the builder starts from decides whether the change
goes in with its fix or the fix goes in alone.

- `change_applied_at_staging`: `staging` holds the change reverted, so with the change applied there uncommitted, the change and its fix
  are one diff.
  - Where nothing lands through `staging`, no revert stands there to be undone, and the tree starts as any other does.
  - A batch's fix-up starts at its batch because its hand-in is one commit on that batch, which the batch's next attempt then runs
    (`docs/instructions/builder/fixup.md`).
- `conflict_handed_out`: the conflict is its builder's to resolve, in the tree where the repair is made. A later change waits
  because git applies nothing over unmerged paths.
  - An apply that fails with no path unmerged leaves no conflict to hand out. No source gives a further reason for the refusal.
- `plain_hold_handed_out_again`: a tree already held is otherwise handed back as it stands. A plain one stands at `develop`'s or `staging`'s
  tip with nothing applied, so nothing done in it could be handed in as the repair. Work in it is its builder's to hand in
  or let go.
  - A plain hold is known by the start the pool recorded, `develop` or `staging`, which only a brief naming no ref records. A tree
    taken with any other start is handed back as before.
- `grown_for_joined_change`: the repair is one builder's, and its tree holds work already done toward it, so a second tree would part the two.
  - The tree moves because a joined change can stand committed in it, handed out before that change was reverted on `staging`. Applied there
    it would add nothing, and the hand-in would leave it reverted.
  - An unmerged path is half resolved, and carrying it would lose what its builder has settled.
  - It is for a repair's ejected changes alone. Any other brief of more tasks than a tree is held for is refused, since a bundle is one hold.
  - A task already handed in from the tree stays handed in. Forgotten, it would be owed again and the tree never freed.
- `taken_up_in_place`: that builder is the repair's one builder already, and the hand-in's refusal tells it to brief the repair on its tree.
  - Released, the tree would be handed to nobody while its builder lives, and the builder would be given another.
  - Once it has ended, nobody is left to hand its work in or let it go. Refused, the repair waits until someone frees the tree by hand.
  - A commit of its own would be left behind by the move, and a merge or a revert is not made over a builder's work.
  - A brief can be killed at any moment, and between the move and the work's return the tree is empty of it.
