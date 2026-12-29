## The rule and its guard (2026-08-24, commit 083fa70193)

- **Weighed**: a README that a session may write like any file, or none at all; a rule in words, or a hook that refuses; and, for
  the hook, any file name that begins with the word, or the whole name with at most one extension.
- **Taken**: none at all, on the GM's words of that day
  (`specs/503-top-level-tidy/rulings-2026-08-24.md`, "A README is written by a human, for a human"):
  `readme_refused`, `knowledge_home` and `wrong_readme_reported`, the first held by a hook that matches the whole name.
  `why.md` has the reasons.
- **Rejected**: an escape. Whatever a session would put in a README belongs where a session reads, so no case for one was seen. Any
  name that begins with the word, the hook's first draft: it refused `scripts/readme-hooks.sh`, so the hook could not be edited
  through the tools it guards.
- **Reopens**: a README loaded into a session's context as a `CLAUDE.md` is.

## One escape, for an edit the GM hands over (2026-09-06, commit 723ecc63a7)

- **Weighed**: the guard kept with no way past it, or one opened, once the GM had told a session to update the link table of the
  research README. That instruction stands in the commit's change to the guard's header; no feature, task or rulings entry records it.
- **Taken**: `gm_delegated_escape`, with a reason naming his authorization and each use recorded.
- **Rejected**: no way past it, which would have refused an edit the GM himself asked for.
- **Reopens**: `README_OK` used, in the span of the last 50 landed tasks, more than once: over 2% of tasks, each use taken as a task
  of its own, a bound from above since the log names no task (a GUESS).

## Where a command writes, not what it names (451 T67)

- **Weighed**: a pattern over the whole text of a command, as the guard had, or the files the command writes; and, for a copy of the
  project outside the main checkout, its path or what its directory is.
- **Taken**: `destination_judged`, `tree_bounds` and `unresolved_refused`; `why.md` has the reasons. The pattern stays only for a place
  that cannot be told. Of 21 refusals logged from 2026-08-31 to 2026-11-21, 6 were a README written in the tree, and all 6 were still
  refused; 10 only held the name, and those passed; 1 was a README in a scratch repository of its own, and it passed. The other 4
  were logged only in part and could not be run again: 3 were edits of the guard's own tests that only held the name, and 1 was cut
  off before any write, so what it was is not known. These figures and those under Rejected are from 451 T67's plan section
  (`specs/451-time-retro-and-efficiency/archive/plan-done/010-T67-T75.md`).
- **Rejected**: the pattern alone, which refused a copy to `/tmp/t58/readme.keep` and let `rm docs/README.md` through. The path alone,
  since builders write in work trees under `/tmp`. Every README refused in a command that makes a work tree, the first draft: run
  over the commands naming a README in the transcripts then kept, it refused 2 good ones, scratch clones of another repository.
- **Reopens**: a refusal of a command that writes no README in the tree.

## A string that holds a quoted string is text (451 T75, built in 451 T67)

- **Weighed**: every one-line string of a Python program read as a possible path, or the ones that hold a quoted string left out.
- **Taken**: the second, under `destination_judged`, as a triple-quoted string already was.
- **Rejected**: the first: it refused a program that wrote a test whose text writes a README.
- **Reopens**: a README of the tree written through a string that was taken as text.

## A variable nothing sets (451 T79)

- **Weighed**: a name that no part of the command assigns read as unknown, or as empty.
- **Taken**: empty, under `unresolved_refused`; `why.md` has the reason.
- **Rejected**: unknown, as the guard had it: bash reads such a name as empty, so `echo x > $UNSET/README.md` writes `/README.md`,
  which is not the tree's, and the guard refused it. Decided in 451 T79's plan section
  (`specs/451-time-retro-and-efficiency/archive/plan-done/012-T78-T85.md`) and built in commit d5e743e846.
- **Reopens**: a README of the tree written through a variable that was read as empty and held a value when the command ran.

## The two homes of a session's knowledge, written here (496 T11)

- **Weighed**: `knowledge_home` and `wrong_readme_reported` left to the document that held them, which feature 496 was retiring, or
  written into this decision.
- **Taken**: written here, each kept as it stood; what the guard refuses did not change.
- **Rejected**: leaving them there, since this decision gave the reason for the rule and did not say where the knowledge goes or what
  to do with a README found wrong.
- **Reopens**: another process decision taking over where a session's knowledge goes, or what is done with a README found wrong.

## What git and a notebook still let through (523 T87)

- **Weighed**: `readme_refused` stated as the guard acts, which lets a README through when git removes or renames it or when a notebook
  carries the name, or as it was decided, which covers any removal and the file a file tool names.
- **Taken**: as it was decided. `why.md` names the two gaps as faults of the guard, and 524 T43 is filed to close them.
- **Rejected**: the guard's reading as the rule: no ruling chose it.
- **Reopens**: a ruling of the GM that a README may be removed or renamed by git, or written by a notebook edit.
- **Measurements**:
  - 2026-12-24T15-25-03Z: no README tracked in the tree; 5 refusals kept in the log, each a README of the tree; no use of the escape;
    the two gaps shown on the built guard.

## Where the code and the text disagreed at the close-out (523 T87, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `readme_hooks.rs` (524 T43): `hit` takes NotebookEdit but reads only `field(input, "file_path")`, so a notebook named as a README is never judged, and why.md itself calls this a fault of the guard. `decide` in `readme_hooks.rs` (524 T43): `decide` refuses only what `hit` finds among the walk's targets, and a README that git removes, renames or puts in place is not among them, as why.md states and calls a fault. `made_trees` in `readme_hooks.rs` (524 T88): the source is `at.unwrap_or(".")`, so the `--git-dir` that MAKES accepts is ignored, and CLONE_VALUED lacks `--filter` and `--shallow-since`. `program_writes` in `readme_hooks.rs` (524 T88): `named(p) && (here.is_none() || tree(p))` counts every README when the program's directory is unknown, an absolute path outside the tree included. `program_writes` in `readme_hooks.rs` (524 T88): `if reads(..named(p)).is_some() { return None; }` lets the whole program through once one README resolves outside the tree, so PY_WRITE is never asked about a second one on a computed base. `without_held` in `readme_hooks.rs` (524 T88): any string holding a quoted string is blanked as "never a path", but an f-string path holds one, so a real destination is erased before it is judged.
- **Taken**: the text stands, decided before the conversion ("judges the file a file tool names"; "its removal too - is refused"; "a README under the new tree's resolved place is the tree's"; "a README outside the tree (a `/tmp` scratch file, a scratch repository of its own) are not"; "a destination the walk cannot resolve is judged by the old write-position rule on its segment, failing closed"; "a README written in the tree" "is refused", an unresolved destination "failing closed"), and the code is to follow, filed as 524 T43, 524 T88.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: NotebookEdit on a README.ipynb in the tree is let through; a wrong write passes: `git rm README.md` in the tree is let through; a wrong write passes: from /tmp, `git --git-dir=/diagram/.git worktree add wt && echo x > wt/README.md` is let through; good work is refused: after a `cd` the walk cannot resolve, a Python write to /tmp/x/README.md is blocked though its place is plain; a wrong write passes: a program that writes `Path('/tmp/x/README.md')` and also `Path(d) / 'README.md'`, d being in the tree, is let through; a wrong write passes: `Path(f"{cfg['dir']}/README.md").write_text(s)` is let through.
- **Reopens**: the GM says a notebook named README.ipynb is a session's working file and not one of the READMEs he keeps for himself (524 T43); the GM says a README that `git rm` or `git mv` takes away is acceptable because git's history still holds his text (524 T43); a work tree added through `--git-dir`, or a repository copied down with `--filter`, is found to hold another project's files, so the READMEs refused under it were never the GM's (524 T88); a Python program started in an unknown directory writes an absolute README path that looked like scratch and it proves to be the GM's file in the tree (524 T88); programs that write one README to a literal scratch path are refused for a second on a computed base, and each of those bases proves to be scratch too (524 T88); the f-strings with a quoted key and a README name that sessions' Python programs hold prove to be test text or messages, never a path written to (524 T88).

## What git names, and a notebook's path (524 T43)

- **Weighed**: for `readme_refused`, the two gaps 523 T87 named closed for `git rm` and `git mv` alone, or for each
  git command that names a file and changes it; and a README's committed text put back by git refused, or let through.
- **Taken**: each such command (`rm`, `mv`, `clean`, `checkout`, `restore`, `merge-file`), since all shared one cause: the guard judged the place git
  runs in, not the files its words name. The committed text put back passes, as `COORDINATOR_ONLY_ORCHESTRATES.git_discards` has it.
  A notebook is judged by its own path.
- **Rejected**: `rm` and `mv` alone: `git checkout <old> -- README.md` replaces the GM's text as surely as a `cp` does.
- **Reopens**: a README of the tree lost inside a directory that a call removed or moved, or the GM saying a README may be removed or
  renamed by git.

## The four faults of the close-out, closed (524 T88)

- **Weighed**: each call 523 T87 named closed alone, or the cause it shows closed for every form that shares it.
- **Taken**: the cause. For `tree_bounds`, a new work tree is judged by the repository git runs on, however the call names it
  (`-C`, `--git-dir`, `GIT_DIR`), and the options of the git call that copies a repository are read from the walk's one list; a
  program in an unknown directory is judged by the full path it spells. For `unresolved_refused`, each README a Python program writes
  is asked for itself, `.write_bytes` and an `open` in a write mode beside `.write_text`. For `destination_judged`, an f-string's
  placeholder is code and not text.
- **Rejected**: the named calls alone: `GIT_DIR=<dir> git worktree add` and `open(os.path.join(d, 'README.md'), 'w')` do the same harm.
- **Reopens**: a program refused for a README on a directory it computed, where such directories prove to be scratch.

## A README reached through a directory (S1466)

- **Weighed**: a further attempt after 451 T67, 524 T43 and 524 T88, not enough because each read the names in a call better, and a
  directory's name is no README's. For `readme_refused`, what tells the READMEs of a directory a call names: the disk walked, with a list of the directories
  of builds and packages to pass over, or git asked (`git ls-files`); and the directory's removal alone, or each call that reaches a file
  so, a glob and a copy into a directory with it.
- **Taken**: git asked, and each such call. Git knows what is the project's: it leaves out what it ignores and what another checkout
  holds, and reads its own pathspecs. A whole checkout removed or moved passes, since a session clears its own work trees; the main one does not.
- **Rejected**: the disk walked: a build directory is large, and each kind of package directory would have to be listed. A copy
  whose source is a variable (`cp $F docs/`) refused unseen: its name is not known before the call runs, and most such files are no README.
- **Reopens**: a README of the tree lost by a call the guard passed, or a removal refused for a README that is not the GM's.

## 2026-12-28: a script's README told after it (S2063)

- **Weighed**: a further attempt after 451 T67, 524 T43, 524 T88 and S1466, not enough because each read the words of a command better, and a name built from variables
  (`'READ' + 'ME'`) is in none of them. One more form read, or the look after the command that S1399 gave the guard files.
- **Taken**: the second, `script_judged_after`, by one look the three guards share. What is read beforehand stays before it, since that
  stops the write.
- **Rejected**: one more form: a shell script file is not read at all, and the ways to build a name have no end. A look by a pathspec that finds
  a README in any case: 0.79 processor seconds a time against 0.71 for the whole tree (measured 2026-12-28).
- **Reopens**: a README of the tree changed by a script and not told; or one told of that the command did not write.

## What an option of a file tool takes (S2074)

- **Weighed**: a further attempt after 451 T67, 451 T79, 451 T295, 524 T88 and S1466, not enough because each taught the walk the forms
  seen until then, and none asked what the options of the tools it reads take. The README guard's own reading of `-t` (S1466) kept
  beside the walk's, or one reader; and that reader for the copying tools alone, or for each tool whose files the walk names.
- **Taken**: one table of the options that take a value, for each such tool, and one reader. For `destination_judged`,
  `cp -t /tmp docs/README.md` writes `/tmp` and passes, `cp -t docs /tmp/README.md` writes in `docs` and is refused, `mkdir -m 755 d`
  writes no `755`, and `sed -i -f prog README.md` writes the README, which the walk had missed. Over the week's 37,400 different
  commands that hold such a tool the reading changed for 15, each wrong before and right now.
- **Rejected**: two readers: they disagreed, and the guard's took the `t` of `install -ostaff` for the option. The copying tools alone:
  the plan review found `mkdir -m 755`, `touch --date` and `truncate --size` misread the same way.
- **Reopens**: a command judged by a word that is an option's value, or a README of the tree written by a file tool the guard passed.

## A README among files no word of the call names (S2075)

- **Weighed**: a further attempt after S1466, not enough because it judged a copy by the names in the call and read no `find` or `rsync --delete`. For
  `readme_refused`, the patterns of `find` and `rsync` read by the guard, or the tool asked itself in a form that changes nothing; and
  each copy of a directory into the tree refused, or the source read for a README.
- **Taken**: the tool asked, and the source read. `rsync -n` names what it would send and delete. `find` runs with each deletion put down
  to a print and every other action left out, and only where git lists a README below the place it starts from. A README git ignores
  where it lands passes, as one git ignores does in a removal.
- **Rejected**: the patterns read by the guard: `find`'s expressions and `rsync`'s filters are each a language of their own, and a part
  misread is a README lost or good work refused. Each copied directory refused: sessions copy directories daily, and hardly any holds a README.
  A merge, a patch, a stash and an unpacked archive mended here too: each is asked in its own way, filed as S2405.
- **Reopens**: a README of the tree lost by a call the guard passed, or a call held for seconds by the search or the dry run.

## A README that a merge, a patch or a stash brings (S2090)

- **Weighed**: a further attempt after 451 T67, 524 T43, 524 T88, S1466, S2063, S2074 and S2075, not enough because each read the files a call names or the disk holds, and here git alone
  knows them. For `readme_refused`, a merge refused wherever it changes a README, or only for the commits no integration branch holds; and
  a source git cannot name yet refused where the tree holds a README, or let through.
- **Taken**: the second of each. The GM's README reaches a session's tree by a merge of `develop` or `staging`, and must. `git log` names
  the files of the other commits, `git apply --numstat` a patch's and `git stash show` a stash's. A patch that git cannot read beforehand is
  looked at after the command (`script_judged_after`); a stash, a pick or a merge is not, since the look would take the GM's own text, put back or brought, for the session's.
- **Rejected**: every such merge refused: it stops the daily merge of `staging` once the GM adds a README. An unknown source refused, as the
  source-block guard does: it would stop each merge of a branch a variable names.
- **Reopens**: a README of the tree lost or brought by a git call the guard passed, or a merge refused for a README of the GM's.

## A README that a command a Python program runs writes (S2807)

- **Weighed**: a further attempt after 451 T67, 524 T88, S1466, S2063, S2074, S2075 and S2090, not enough because of a plain bug: the guard judged the files a
  program's code writes and not the commands it runs. For `destination_judged`, a list of the writing calls read in the program, or each
  command handed to the judging the shell's own get.
- **Taken**: the second: `tree::program::commands`, as the make-only guard reads it (S2801).
- **Rejected**: a list of calls: it would teach the walk again, form by form.
- **Reopens**: a README of the tree written by a command a Python program runs that the guard passed.

## A README that a Perl, Ruby or Node program, or a command it runs, writes (S2812)

- **Weighed**: a further attempt after 451 T67, 451 T79, 523 T87, 524 T43, 524 T88, S1466, S2063, S2074, S2075, S2090 and S2807, not enough because of a plain bug: S2807 read the commands of Python
  programs alone. For `destination_judged`, a reader of commands for each language, or each program rewritten in Python's spelling
  for the one reader; and the program placed by a walk of its own, or by the walk that places a Python program.
- **Taken**: the second of each (`make_only_hooks/runs.rs`): a Python stand-in takes the program's place in the command, so a `cd` before it counts
  and a program that is only a commit message's text is none. The make-only guard shares the reading, so a guard file written so is refused too.
  A file the program writes, moves or removes itself is read as the shell's line that does the same (`tee f`, `: > f`), which is what S2814 asks.
- **Rejected**: a reader for each language: three more to teach each form. A function's parameter and a path object's method are not
  read; what they change is told after the command (`script_judged_after`).
- **Reopens**: a README of the tree written by such a program that the guard passed, or a program refused for a command or a write it does not make.
