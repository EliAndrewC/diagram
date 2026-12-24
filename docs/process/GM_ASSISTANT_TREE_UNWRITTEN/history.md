## 2026-10-26: a guard on writes in gm-assistant's main tree (429 T03)

- **Weighed**: a remembered note telling sessions to edit from a separate tree, or a guard; and whether a guard matches a mention of the
  tree or a write in it (429 T03's plan section).
- **Taken**: a guard, `no_main_tree_write`, with `two_routes`, `judged_by_landing`, `other_places_pass` and `escape_bash_only`.
  The GM asked on 2026-10-26 that tooling and not memory carry such rules, and approved this one among four
  (`specs/429-memory-rules-as-guards/request.md`). The incident is diagram#10, 2026-10-20.
- **Rejected**: the note, which the GM's request calls unreliable; and matching a mention, which would refuse a `grep` or `cat` of
  the tree.
- **Reopens**: gm-assistant's push no longer refusing a tree with uncommitted changes.

## 2026-11-20: a Python program that only reads passes (451 T31)

- **Weighed**: every `python3 -c` as a write where the shell stands, or its code read for whether it writes.
- **Taken**: the code read, in `judged_by_landing`: a command that only read files was being refused as a write.
- **Rejected**: every `-c` a write, which refuses correct work.
- **Reopens**: a program that writes read as one that only reads.

## 2026-11-20: a Python program fed from a heredoc is judged too (451 T42)

- **Weighed**: a program on standard input left unjudged, or its body read as a `-c` program's is.
- **Taken**: the body read, in `judged_by_landing`. Of 331 recorded commands running a program that writes while standing in this
  repository's main checkout, the guard there let 301 through.
- **Rejected**: leaving it unjudged, since a heredoc that writes then goes unseen.
- **Reopens**: a heredoc that only reads refused.

## 2026-11-26: git is known however it is spelled (451 T295)

- **Weighed**: the exemption of git read from the command's first letters, or from the program the command runs.
- **Taken**: the program, in `git_writes_left`; it is wider by a git command behind `A=1` or `timeout 5`.
- **Rejected**: the first letters: the shared reader now knows git by its path, so `/usr/bin/git` would be refused where `git` passes.
- **Reopens**: a git command writing in the tree past both guards.

## 2026-12-01: a tree under `.worktrees/` is a separate tree (463 T019)

- **Weighed**: the older trees' directory alone as separate, or the `.worktrees/` layout with it.
- **Taken**: both, in `other_places_pass`, through the reader the tree guards share. The refusal's text was left as it was,
  gm-assistant's layout not being feature 463's to move.
- **Rejected**: the older directory alone, which would take a write in a tree of the new layout for one in the main tree.
- **Reopens**: a third layout.

## 2026-12-16: the records in a common git directory are no part of a checkout (485 T157)

- **Weighed**: `.git/l7r-*` as the main tree's, or as outside it.
- **Taken**: outside it, in `other_places_pass`, which has it from the shared reader: the main-tree guard was refusing a
  close-out's reply written there.
- **Rejected**: the main tree's, since the common git directory is not the checkout.
- **Reopens**: a file of the checkout kept under such a path.

## 2026-12-24: two faults of the code named, the rule kept (522 T06)

- **Weighed**: the card stating what the guard does today, or what was decided.
- **Taken**: what was decided. The refusal's retired route (`two_routes`) is filed as 522 T74, and git's redirect into the tree
  (`no_main_tree_write`) as 522 T75.
- **Rejected**: the card following the code, since no ruling changed either rule.
- **Reopens**: gm-assistant's procedure offering no separate copy at all, which leaves the issue as the one route.
- **Measurements**: the guard's firings, over the month the log holds.
  - `measurements/results/2026-12-24T07-33-09Z/`: 2 blocked and 0 escaped since 2026-11-23; one of the blocked was this task's own probe.
