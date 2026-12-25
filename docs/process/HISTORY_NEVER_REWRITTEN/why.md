Several sessions push to one repository, and what the project has verified is recorded against the commits and content that were
tested. A rewrite harms both without a word: it can drop another session's commits, and it leaves a paid verification pointing at
commits that no longer exist. The history is also the project's record of what it decided. So work is joined by real merges, with
their parents kept, and a mistake is mended by a further commit.

- **`force_push_refused`**: the work a force push loses is somebody else's, and the one who finds out is not the one who did it. A session
  once answered a rejected push with a force push and overwrote main's branch for a while; it was recovered from the reflog. The
  guard covers every branch and takes `--force-with-lease` as the plain flag; no source says why it is not main alone, nor weighs the
  lease apart. A `+` refspec and `--mirror` overwrite a remote branch as the flag does. What a script or a make target runs inside
  is not read here either (`rewrite_refused`).
- **`rewrite_refused`**: these four are the commands named by the commit that wrote the ruling down (b3bb3782d6), in the project's
  instructions and in the guard; the GM's own words are not recorded. The rule that commit put in the constitution spoke of
  amending shared commits, while the guard has refused every amend from its first day; no source says why an unpushed
  commit is held to it too. Nor does one say why other ways to change history, such as `git filter-branch` or a reset, are not
  named. The guard reads a command and not the repository it runs in, so a throwaway repository under `/tmp` is refused alike. It reads what a session types in the Bash
  tool, never what a script or a make target runs inside, and no source says why those are left out; the same boundary holds for
  `force_push_refused`. `git pull --no-rebase` passes: it is the flag that forbids the rewrite, and
  `--rebase=false` says the same. A pull's `--squash` is the squash merge under another command.
- **`rebase_abort_passes`**: a landing refuses to run over an unfinished rebase and prints this command as the way out, so refusing it
  would leave a session no way on. The abort puts the branch back where the rebase began. Every other form of
  `git rebase` stays refused, `--continue` among them, which would finish the rewrite.
- **`git_however_spelled`**: a refusal with no escape is worth nothing if a different spelling walks past it.
  So the guard reads the command's words and options as git does, not its text against a list of spellings.
  Two things are not read. A name the shell builds (`$GIT`, `g\it`) is not, a limit accepted unexplained: the line of the task that
  set it records no reason. A rebase, a mirror or an alias kept in a configuration file is not, because the guard reads
  the command and not the repository; one the command itself gives by `-c` is read.
- **`mention_passes`**: a message about the rule does not break it.
- **`no_escape`**: a "never" with an escape stops meaning never.
