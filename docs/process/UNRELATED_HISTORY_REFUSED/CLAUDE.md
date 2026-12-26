A tree left on a history main no longer has is refused at its sync and its push, and remade, never merged

- `unrelated_tree_refused`: `scripts/sync-with-main.sh sync-in` and its push stop before anything is merged or pushed where a tree's
  HEAD and `origin/main` have no commit in common, or where HEAD holds a commit that a rewrite of main replaced: one that
  `origin/main` does not hold and that a row of the records on `origin/main`, `.tooling/logs/history-rewrite-*`, gives another id. A
  record that cannot be read stops them too; a main with no record is asked the first question alone. A tree with no HEAD or no
  `origin/main` is not judged. A rewrite of main is seen only once its record is on main in that form, `<old id> <new id>` a row.
- `remade_never_merged`: no token passes the refusal. Instead run the commands it prints: a fresh worktree from `origin/main`, the
  tree's own unpushed commits cherry-picked into it, and the old tree retired. The printed `git log` lists every commit of HEAD that
  no remote branch holds, old main's included: pick the tree's own out of it, those the record does not list.
  It leaves out the tree's own commits that a remote branch, such as its backup branch, already holds: find those in that branch's
  log and cherry-pick them too, before the old tree is retired.
- `first_pass_says_it_alone`: a landing's first pass asks the same question before any other. So does the first pass the lane asks
  of a fix-up it makes itself, before putting it on the batch with no builder; it asks none where every crate fixed is under
  `rust/gate` or `rust/guard`, or where a red of format alone was fixed by whitespace alone. Where the question refuses, that is the
  one refusal printed, and the pass has written nothing. A builder's hand-in asks it only where the setting `hand-in-base` is not
  `staged`; it is `staged` now, by the GM's ruling, so a hand-in does not. A builder's fix-up of a red batch never asks it, at any
  setting.
