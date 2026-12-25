The hand-in stages its tree whole, so a log redirected by a relative path, or a working file left in the tree, is committed with the
task's work and lands. Neither the tests nor the lint sees it, and one such file was 27 MB.

- `root_scratch_refused`: it refuses and does not quietly leave the file out, so that the builder learns the redirect was wrong
  and does not lose sight of a log it meant to read.
  - At the root a file is told by its name, since no project file there has such a name. Under the three directories it is
    told by the directory, since no tracked work stands in them.
  - Below the root nothing is told by name: measurement records carry the `<feature>-t<n>-` prefix as work.
  - It has no escape because, when it was made, it had met no correct file.
  - Its limit: a root scratch file of another name, a `.txt` or a `.md` with no task in it, passes, because a rule wide enough
    to take it would refuse project files. A lane repair's `main-r<n>-` prefix is not among the names; why is not recorded.
- `scratch_set_aside`: the files are moved away once for the whole run, because the hand-in stages the tree at several places and
  one move covers them all. They are put back because they are the builder's, who may still read them.
  - The move stands beside `.gitignore`, which names the same places, for a tree whose ignore file lacks them.
  - The code falls short in one case: a file there that a builder staged by force (`git add -f`) is no longer untracked, so it
    is not moved, and it is committed.
  - `.scratch/` and `.out` are the places builders were found to use that the refusal did not take. Why these are set aside where
    the other places are refused is not recorded.
  - Only the root's `.out` files are taken: one below the root is work.
- Both stop at the hand-in, where the whole tree is staged. A commit made by hand, or a filing of `specs/`, is read by neither.
