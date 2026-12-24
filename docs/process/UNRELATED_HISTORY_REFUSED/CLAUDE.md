A tree that shares no commit with main's history is refused at its sync and its push, and remade, never merged

- `unrelated_tree_refused`: where a tree's HEAD and `origin/main` have no commit in common, as after main's history was rewritten,
  `scripts/sync-with-main.sh sync-in` and its push stop before anything is merged or pushed. A tree with no HEAD or no `origin/main`
  is not judged.
- `remade_never_merged`: no token passes the refusal. Instead run the commands it prints: a fresh worktree from `origin/main`, the
  tree's unpushed commits cherry-picked into it, and the old tree retired.
- `first_pass_says_it_alone`: a landing's first pass, and that of the fix-up the lane makes itself, ask the same question before any
  other; where it refuses, that is the one refusal printed, and the pass has written nothing. A builder's hand-in asks it only where
  the setting `hand-in-base` is not `staged`; it is `staged` now, by the GM's ruling, so a hand-in does not.
