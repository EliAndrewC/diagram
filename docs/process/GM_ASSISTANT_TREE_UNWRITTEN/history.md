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
- **Taken**: the code read; the reason is `judged_by_landing` in why.md.
- **Rejected**: every `-c` a write, which was refusing commands that only read files.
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
- **Rejected**: the first letters: reading git by its bare name alone let `/usr/bin/git worktree add` pass every tree guard.
- **Reopens**: a git command writing in the tree past both guards.

## 2026-12-01: a tree under `.worktrees/` is a separate tree (463 T019)

- **Weighed**: the older trees' directory alone as separate, or the `.worktrees/` layout with it.
- **Taken**: both, in `other_places_pass`, through the reader the tree guards share.
- **Rejected**: the older directory alone, which would take a write in a tree of the new layout for one in the main tree.
- **Reopens**: a third layout.

## 2026-12-16: the records in a common git directory are no part of a checkout (485 T157)

- **Weighed**: `.git/l7r-*` as the main tree's, or as outside it.
- **Taken**: outside it, in `other_places_pass`, through the shared reader; the reason is in why.md.
- **Rejected**: the main tree's, under which the main-tree guard was refusing a close-out's reply written there.
- **Reopens**: a file of the checkout kept under such a path.

## 2026-12-24: two faults of the code named, the rule kept (522 T06)

- **Weighed**: the card stating what the guard does today, or what was decided.
- **Taken**: what was decided. The refusal's retired route (`two_routes`) is filed as 522 T74, and git's redirect into the tree
  (`no_main_tree_write`) as 522 T75.
- **Rejected**: the card following the code, since no ruling changed either rule. It would also accept what the faults do: a refused
  session's edit could not land by the first route, and a git redirect would leave the main tree dirty.
- **Reopens**: gm-assistant's procedure offering no separate copy at all, which leaves the issue as the one route; a copy made by its
  current procedure refused by its sync while one in the older trees' directory lands (522 T74); or the git-write guard found
  already refusing a git command's shell redirect into the main tree, so that a refusal here only repeats it (522 T75).
- **Measurements**: the guard's firings, over the month the log holds.
  - `measurements/results/2026-12-24T07-33-09Z/`: 2 blocked and 0 escaped since 2026-11-23; one of the blocked was this task's own probe.

## 2026-12-24: a file git fills is a write in the tree (522 T75)

- **Weighed**: every target of a git command left to the git-write guard, or git's own writes alone.
- **Taken**: git's own writes alone, in `git_writes_left`. The file of a git command's redirect, and the one a reading subcommand's
  output option names (`git diff --output=`, `git archive -o`, `git format-patch`), are `no_main_tree_write`'s.
- **Rejected**: every target left, under which both guards passed `git show HEAD:a.md > <a file there>` and the output options.
- **Reopens**: the git-write guard refusing such a file itself.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 2 of the last 500 landed tasks.
- **Rejected**: 2%, the line of the busier guards: this one fired twice in the week, so 10 cases in 500 would never come.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - no escape and 2 refusals in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks, one of the two wrong (it only read
    there, 2026-12-23T20:24:26Z); neither falls in the newest 500.
- **Reopens**: sessions sent to work in that tree more often, which would make 2 a small share of the guard's firings.

## 2026-12-26: a tree's own logs in its git directory are no part of a checkout either (S1412)

- **Weighed**: the shared reader now passes `.git/worktrees/<tree>/<name>` unless `<name>` is one of git's own, for the main-tree
  guard's sake; this guard reads by it too.
- **Taken**: `other_places_pass` takes them in, as it did `.git/l7r-*`: no file of the checkout lies there.
- **Rejected**: a reader of this guard's own, which would tell the same path two ways.
- **Reopens**: a file of the checkout kept under such a path.

## 2026-12-28: a script's write told after it (S2063)

- **Weighed**: a further attempt after 451 T31, 451 T42 and 522 T75, not enough because the rule was too loose: the last read git's forms alone, and the first two read an inline program's code for whether
  it writes, and take the place from where the shell stands, so a program started elsewhere that opened a file of the tree by its full path
  passed. The paths a program spells read before it runs, or the look after the command that S1399 gave the guard files.
- **Taken**: the second, `script_judged_after`, by one look the three guards share. It sees a write whatever language or path made it.
- **Rejected**: the paths read beforehand: a script file is not read, and the ways to build a path have no end. The tree looked at after every
  script, whether or not it is named: a gm-assistant session's change would be laid to it.
- **Reopens**: a file of the main tree changed by a script and not told; or one told of that another session changed.
