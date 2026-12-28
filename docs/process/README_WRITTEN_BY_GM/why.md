`readme_refused`: a directory's `CLAUDE.md` is loaded into a session whenever work happens there, and a README is not, so what a
README tells a session is found only by luck. The case behind it: the rule that a shared append-only log must be a directory stood in
a README. A session read that file, quoted it, and hours later made the log a single file. A README is also a person's writing for
people, so changing one is not a session's to do.

- The name is matched whole, so a file whose name only begins with the word (`readme-hooks.sh`) passes: it is no README.
- A removal is refused as a write is, since either changes what the GM wrote.
- So is one that git removes, renames or puts in place: `git rm`, `git mv`, `git clean`, `git merge-file`, and a `checkout` or `restore`
  that names it and takes another revision's text or a conflict's side. Putting the committed text back passes, since none of it is the
  session's (work not yet committed is `docs/process/UNCOMMITTED_WORK_NOT_DISCARDED/`'s to keep), and so do a dry run and `git restore --staged`, which
  leave the file as it is.
- A README is also reached through a directory or a glob the call names: one a removal, a move or git takes with it (`rm -r docs`,
  `git mv docs old`, `git clean -fd`), and one put into a directory (`cp /tmp/README.md docs/`). Git is asked what the directory holds,
  so a README it ignores (a build's, a package's) is none of the project's, and a whole checkout but the main one may be removed or
  moved, the project keeping the text.
- So is one that comes or goes with files no word of the call names: in a directory copied or moved into the tree (`cp -r /tmp/x docs/`),
  by what `rsync` writes, deletes (`--delete`) or takes away (`--remove-source-files`), or by a `find` that deletes (`-delete`, `-exec rm`, `| xargs rm`). `rsync` is asked
  by its own dry run and `find` by a search that only prints, so what their patterns leave out passes. One that git ignores where it
  lands passes, and so does a copy that leaves the text as it stood. A search is given 10 s (a GUESS), and past it the call is judged by
  what it said so far, since all the guards of a call share one time limit.
- One that git brings from a commit, a patch or a stash is named in no word of the call, so git is asked for the files first. A merge or a
  pick brings what no integration branch (`main`, `develop`, `staging`, here or on a remote) holds yet: what one holds is the GM's own text,
  and passes. A revert is judged by all it undoes, and a merge by the
  strategy `ours` by all it merges, since either can take the GM's text away.
- Where git cannot say beforehand, the call passes: a commit or a stash that a variable names or the same command makes, since most
  bring no README. A patch that another program makes (`git show x | git apply`), or that `patch` applies, is looked at after, under
  `script_judged_after`. That look counts no merge or pick, whose commits may be the GM's, so one passed so is not told.
  The reading of the history is given 10 s (a GUESS), and past it the call is judged by what git said so far.
- It falls short in one place. A README that an unpacked archive brings passes: a fault of the
  guard. The rule holds there too, and so it does where nothing on the disk tells before the call runs: a README that an `rsync`
  from another host writes, which could only be asked over the network, and one in a directory that the same command makes first.

`knowledge_home`: those are the two places a session does read, and the refusal names both. It covers what a session needs in order to
act; what is meant for people is the GM's to put in a README or leave out. No guard asks where such knowledge went.

`wrong_readme_reported`: a wrong README is still the GM's text, so the session's part ends at saying what is wrong and what it would
put instead. Nothing checks this. A session that makes the correction unasked meets `readme_refused`.

`tree_bounds`: builders write in work trees of the project made under `/tmp`, and a README there is the project's, so a copy is known by
what the directory is.

- A directory is a copy when its git directory is the project's own, or when its origin is this repository by any address. An origin
  that is a local repository is followed up to three times to see whether it leads here. If the third repository's own origin is
  neither the tree nor this project's address, the directory passes as outside the tree, though a longer chain might still lead
  here. A limit is needed because local origins can chain without end; three is a GUESS, above the longest chain found among 1,289
  work trees on 2026-11-21, which was one.
- The project's shared git directory lies inside the main checkout, so a README among the handoff files kept there is the tree's.
- A work tree that the command itself makes is not on disk yet, so it is judged by what it is made from: the source a copying call names,
  or the repository `git worktree add` runs on, which a `-C`, a `--git-dir` or `GIT_DIR` may name. A README under its place is the tree's
  and one beside it is not.
- A README elsewhere is no part of this project, and refusing one had stopped good work in a scratch repository. A directory that
  `mktemp` makes is scratch.

`destination_judged`: a command holds the name without writing the file in many ways - a test's text, a `sed` script, a copy's source -
and refusing those had stopped good work. A program run by a shell's `-c` is read as a command of its own. In a Python program only the lines that write are read, and there a
string that itself holds a quoted string is taken as text, since it is most often the text of another program and not a
place. What an f-string holds in a placeholder is code and not its text, so `f"{cfg['dir']}/README.md"` is a place, and one that cannot
be told.

`unresolved_refused`: the guard cannot run the command to learn the place, so in the write positions the rule names it fails closed: the
GM's text is not changed on a guess.

- Other forms pass where a variable read from input names the place: `read D; rm $D/README.md`, `git rm $D/README.md`,
  `touch $D/README.md` and `cp -f a $D/README.md` are let through. The write positions are those of the guard's earlier pattern, kept for a place that cannot
  be told so that a README such a command only reads (`cp docs/README.md $UNSET/x.md`) passes. No source explains why `rm`, `touch`
  and a `cp` with a flag were left out.
- It covers a place named by a variable read from input, a new work tree whose place cannot be told, and a README joined onto a
  directory that a Python program computes. For such a work tree, every README the command writes is refused.
- In a Python program the write positions are `.write_text`, `.write_bytes` and an `open` in a write mode. Each README there is asked
  for itself, so one at an outside path does not answer for another. A removal, a `.touch()`, a rename and a `shutil` copy onto a
  computed directory pass, as `rm` and `touch` do in a shell command.
- A Python program started in an unknown directory is judged by the place it spells: a full path is known, a relative one is not.
- A variable that nothing sets is empty, as the shell reads it, so its place is known and is judged by `tree_bounds`.
- It has no escape of its own. Beside `readme_refused`, `README_OK` opens it for a delegated edit and no other.

`script_judged_after`: a name or a place that a program builds is in no word of the command, and most programs that build one write no
README, so refusing them beforehand would stop good work. Git is asked once the command has run which READMEs changed. The write is made by
then, so the message is about undoing it; removing a new README takes the token, since `readme_refused` covers any removal.

- The trees looked at are the project's that the command starts in, goes to, or spells a path of, itself or in its script. A README that
  git ignores, or one in a tree nothing names, is not told.

`gm_delegated_escape`: the GM may hand over one edit, and the reason carries his words so that the log shows whose authority it rests
on. A token with no reason is refused, whatever the command does. The guard checks only that a reason is there (at least two words
and eight characters, `docs/process/GUARD_ESCAPE_STATES_REASON/`); that it quotes him is the session's to keep. The guard looks for the token in a shell command alone, so a token in the text of a Write
or an Edit opens nothing; why no form was given to the file tools is unexplained.
