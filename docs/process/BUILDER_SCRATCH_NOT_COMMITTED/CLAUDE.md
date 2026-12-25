No builder's scratch file is committed: its hand-in refuses one where it must not stand, and sets aside the rest

Scratch goes outside the tree, at `/tmp/<feature>-t<n>-*` or in the session's scratchpad. Both rules are the hand-in's
(`make builder-done`), a task's, a batch's fix-up's and a repair's alike. A tracked file's change or removal is work.

- `root_scratch_refused`: the hand-in is refused, nothing done, where the tree holds a new file, untracked or staged, under a root
  `scratchpad/`, `scratch/` or `tmp/`, or one at the root named as scratch is: ending `.log` or `.jsonl`, or holding
  `<feature>-t<n>-` or `standalone-s<n>-`. Instead: run the `rm` the refusal prints for each, or move a file that is work to a
  place below the root outside those three, and hand in again.
- `scratch_set_aside`: untracked files under a root `.scratch/`, and root files ending `.out`, are moved out of the tree for the
  hand-in's whole run, counted in one line of its output, and put back at its end; after a killed run, by the next one. It runs
  first, so it takes an untracked root `.out` that carries a task's prefix; a staged one is refused by that prefix. Where a
  move fails the hand-in is refused, nothing done. Instead, for a file there that is work: move it elsewhere in the tree.
  `.gitignore` names both places too.

No escape for either.
