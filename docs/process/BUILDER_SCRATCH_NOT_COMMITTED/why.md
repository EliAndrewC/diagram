The hand-in stages its tree whole, so a log redirected by a relative path, or a working file left in the tree, is committed with the
task's work and lands. Neither the tests nor the lint sees it, and one such file was 27 MB
(history.md's entry on `.scratch/`).

- `root_scratch_refused`: a file left out silently would hide a log the builder meant to read (history.md). Why it is refused, and
  not left out and named, is not recorded.
  - At the root a file is told by its name, since no project file there has such a name. Under the three directories it is
    told by the directory, since no tracked work stands in them. They are taken at the root alone because directories of
    the same names deeper in the tree hold tests' sources.
  - A standalone task's scratch has its own form, `standalone-s<n>-`, because its name has no feature number and no `t`, which
    `<feature>-t<n>-` is told by.
  - Below the root nothing is told by name.
  - It has no escape because, when it was made, it had met no correct file.
  - Its limit: a root scratch file of another name, a `.txt` or a `.md` with no task in it, passes. A lane repair's `main-r<n>-`
    prefix is not among the names; why is not recorded.
- `scratch_set_aside`: the files are moved away once for the whole run, so that one move covers every staging of it. They are put
  back because they are the builder's, who may still read them.
  - The move stands beside `.gitignore`, which names the same places, for a tree whose ignore file lacks them.
  - A file there that a builder staged by force (`git add -f`, or `git add -N`) is taken out of the index too: staging it does not
    make it work, and the hand-in would commit it. New is told against the tree's HEAD, so a file HEAD holds is work.
  - `.scratch/` and `.out` are the places builders were found to use that the refusal did not take. Why these are set aside where
    the other places are refused is not recorded, nor why `.scratch/` is taken at the root alone.
  - Only the root's `.out` files are taken: one below the root is work.
- `root_scratch_refused` and `scratch_set_aside` both stop at the hand-in, where the whole tree is staged. A commit made by hand,
  or a filing of `specs/`, is read by neither.
