Twice in two days a conflicted merge was committed with its markers still in it, the second time across 23 files. The harm was
the commit, not the staging: history here is never rewritten, so a marker that lands stays, and that merge was redone from its
base, about an hour's work. `git add -A` says nothing of what it swept up, so a guard reads the files before git takes them.

- **`conflict_refused`: the content is the harm.** A marker is refused however it arrived - a merge, a patch, a typo - and
  the end of a resolved merge, `git add -A` with the merge still open, passes.
  - Two markers of the three are enough because a hand resolution that deletes only the closer leaves the other two. One alone
    passes: seven `=` underline a Markdown heading, and prose about merges names the others. Out of order they pass too, as
    git never writes them so.
  - Column 0 tells a conflict from prose, because git writes each marker at the start of a line wherever the conflict falls,
    inside a fenced block as well. So an indented or inline example passes and a fenced one at column 0 is refused.
  - It does not see a conflict that leaves no markers, a binary file's or a file deleted on one side: an accepted limit. The
    tracked scan sees none either.
  - It reads the files before the command runs, so it cannot see a resolution the command is about to make. An add of a file
    the command itself rewrites is passed all the same, because an add is not the harm: if the resolution fails, the staged
    copy still holds the markers and the next commit is refused for it. An append is no resolution, and neither is a change made
    after the file's last add, which staged it as it was. The reader of a command's writes shows no add spelled `git stage` or
    run from a string a shell is given, so one of those is taken to come after every change: a gap, closed at the next commit.
  - With a commit in the same command the add is refused, because nothing reads the file between the two. So is a write the
    guard cannot read, such as one a script file makes.
- **`asked_of_git`: git alone knows what its arguments mean.** `-A`, `.`, `-u`, a directory and a glob are answered by
  `git add --dry-run`, so `git add .` in a clean directory passes while a conflict stands elsewhere. The command's `cd`, `-C`
  and assignments are followed so that git is asked where the command would run it, each from where it stands to the next of its
  name. A value that a loop, `read` or `$(...)` gives is known only as the command runs, so a git call placed by one is not read:
  a gap, left to `tracked_scanned`.
  - The command is read as a shell reads it, because a conflict is staged all the same by `git stage`, on a later line, in a
    subshell, or by a string or a heredoc a shell runs. A subshell's `cd` ends with it.
  - Each file is judged by the copy the command takes. A plain commit takes the index, so a file staged with its markers and then
    mended on disk alone is refused, unless an earlier add in the command stages it again, and one in conflict on disk alone
    passes. Under `-a`, for a file the index holds, or with paths named, the copy on disk is what lands. `git commit -i <paths>` takes
    its paths from the disk and the other staged files from the index, and is read so.
  - Git is asked on a private copy of the index, so another process holding the index lock hides no conflict.
  - A file that is not text, or is gone, is skipped rather than guessed at. A command git cannot answer
    passes too, its empty answer read as no files; no source gives a reason for passing it rather than refusing it.
  - It reads a command's `git add` and `git commit` alone. The `--continue` of a merge, cherry-pick, revert, rebase or
    `git am` commits the index and is read as a commit is. Those commands without it are not read, and no source gives a reason for
    stopping at the two; a marker one of them
    commits is left to `tracked_scanned`. A git call in a script file, in backquotes, or behind a program other than a
    shell that runs a string, such as `ssh` or `su -c`, is not read, and `--git-dir` and `--work-tree` are passed over and not
    followed: accepted limits, left to `tracked_scanned`.
- **`tool_commits`: a commit made inside a program is no tool call**, so the guard never reads it. Builders' work reaches
  history that way, so both commands ask the detector themselves. No other command that commits is held by this rule:
  `make file-staged` commits and files without asking the detector, and what it files is left to `tracked_scanned`. No source
  gives a reason for drawing the line at these two. They take no escape; a file that must show a conflict declares it.
- **`tracked_scanned`: the guard can be escaped, and a marker can come by a commit no hook saw.** It runs at the push as
  well as in `make static` because what lands a marker is a merge, whose files may be notes and records alone, and such a
  landing runs no static checks. Each place runs the detector's self-test too, so a detector that has stopped firing fails
  there. It has no escape but `file_declares`.
- **`file_declares`: the exemption is argued in the file and can be listed.** It must open its line with a real reason, two
  words or more and not the `<reason>` a document writes as a placeholder, so a file that only mentions the token is still checked. The
  whole file
  is then unseen by every check here, a real conflict in it included, which is why `make audit` lists each one. The first 40
  lines are the place `FILE_SIZE_OK` is read in, taken for likeness and not measured.
- **The escape from `conflict_refused` and `asked_of_git`** is for the one command that must stage a file with its markers in,
  where they will not reach this repository's tracked files: a scratch repository. A tracked file that will keep its markers,
  a fixture included, takes `file_declares` instead, since the tracked scan takes no command's escape. The two-word,
  eight-character floor is `GUARD_ESCAPE_STATES_REASON`'s.
