A repair's hand-in lands on `staging`, where the ejected change stands reverted. What the builder starts from decides whether the change
goes in with its fix or the fix goes in alone.

- `change_applied_at_staging`: `develop` can still hold the change committed. In a tree started there the hand-in would carry the fix
  only, onto a branch without the code it mends, and would not build. Uncommitted, the change and its fix are one diff.
  - Where nothing lands through `staging`, no revert stands there to be undone, and the tree starts as any other does.
- `conflict_handed_out`: refused, the repair would have no tree to be mended in, and the conflict is its builder's to resolve. A later change waits
  because git applies nothing over unmerged paths.
- `plain_hold_handed_out_again`: a tree already held is otherwise handed back as it stands. A plain one stands at `develop`'s or `staging`'s
  tip with nothing applied, so nothing done in it could be handed in as the repair. Work in it is its builder's to hand in
  or let go, never moved under them.
  - A plain hold is known by the start the pool recorded, `develop` or `staging`, which only a brief naming no ref records. A tree
    taken with any other start is handed back as before.
- `grown_for_joined_change`: the repair is one builder's, and its tree holds work already done toward it, so a second tree would part the two.
  - The tree moves because a joined change can stand committed in it, handed out before that change was reverted on `staging`. Applied there
    it would add nothing, and the hand-in would leave it reverted.
  - An unmerged path is half resolved, and carrying it would lose what its builder has settled.
  - It is for a repair's ejected changes alone. Any other brief of more tasks than a tree is held for is refused, since a bundle is one hold.
  - A task already handed in from the tree stays handed in. Forgotten, it would be owed again and the tree never freed.
