## 2026-12-27: the look after a script goes where every guard file stands (S2173)

- **Weighed**: a further attempt after 477 T307 and S1399, not enough because each guard had a list of places of its own, and nothing
  held it to the one list. S1399's look asked git about `docs/settings`, a link since 2026-12-25, and git reports nothing for a file behind
  a link; the work budgets moved on 2026-12-27 to a path it never asked about. A script's write to either was not told.
- **Taken**: `script_judged_after` stands as it was; its places stand beside `files_held`'s list, and that list's test fails for a held file
  under no place.
- **Rejected**: asking git about the whole tree, with no list: about 160 ms an ask against 52, twice for each command that starts a script
  (measured 2026-12-27). So a `Makefile` below the root, which no tree has, is not looked for.
- **Reopens**: a guard file that `files_held` names and a script changed untold in a tree the look went to.

## 2026-12-29: the four refusals S2766 left (S2791)

- **Weighed**: a further attempt after S2340, S2541 and S2766, not enough because of a plain bug: S2766 named these four and mended four
  others. Following each form, or judging only by where writes land.
- **Taken**: each form, `shell_route`: a name only handed to the argv of a project script's subcommand is read; a quoted word spelling a stored prose heredoc is
  not read by the Python patterns; a path under `/tmp/` with a computed rest lands there; a lambda that writes nothing, a directory made,
  `git show`'s revision and `diff` no longer stop a program's writes from being placed.
- **Rejected**: letting a computed argument of any git command through: most git subcommands write by an argument's value.
- **Reopens**: a guard file written from a shell that one of these readings let through.
- **Measurements**: `docs/process/GUARD_EDIT_STATES_REASON/measurements/2026-12-29/s2791-refusals/results.md`.

## 2026-12-29: four readings that refused a write of no held file (S2766)

- **Weighed**: a further attempt after S2099, S2113, S2340, S2055, S2220 and S2541, not enough because of a plain bug: each mended the forms in its
  own list, and these were in none. Judging every reading by where its write lands, or mending the four forms.
- **Taken**: the four forms, `shell_route`: a tree's `rust/guard/` name set under a directory inside the tree is no file; a heredoc stored under
  `/tmp` that the command runs nowhere is not read by the Python patterns; `l7r-hook` ending a longer name is none; a command naming
  `worktree add` judges by name only what stands in scratch. The text patterns also hold the project's own guards, as `named` does.
- **Rejected**: judging every reading by where its write lands: the patterns are there for writes the walk cannot place.
- **Reopens**: a guard file written from a shell that one of the four readings let through.
- **Measurements**: `docs/process/GUARD_EDIT_STATES_REASON/measurements/2026-12-29/s2766-refusals/results.md`.

## 2026-12-27: a guard file's path joined from pieces (S2099)

- **Weighed**: a further attempt after 449 T227, 451 T87, S1399 and S2173, not enough because the first two read a path only where the text
  spells it in one piece, and the last two look only after the write. S1363's program held `G='rust/guard/'` and handed `G+'command_rules/..'` to its own
  function; five guard files were written with no reason given. One more form read, a join read as the path it makes, or S1399's look alone.
- **Taken**: the second, `shell_route`: each join of literals, by `+`, `/`, an f-string, `Path` or `os.path.join`, is read as one literal
  before every other reading. With a computed piece it counts only where it reaches a write. Of 63,495 commands of a week, 20 are newly
  refused; 19 of them write a guard file and 1 only reads one through git.
- **Rejected**: S1399's look alone: it tells of a write already made, and this rule stops one. Every join with a computed piece: 5 more
  commands that only read the guards' files would be refused.
- **Reopens**: a guard file written by a Python program through a join that this reading let through; or, of its refusals, more than 1 in 10
  of programs that write no guard file.

## 2026-12-27: a guard's source in a builder's tree is asked its reason once (S2220)

- **Weighed**: a further attempt after 164 FR-005, 449 T227, T229, 467 T23, 494 T41, S1399, S2099 and S2173, not enough because each asks the reason
  at the write, where the hand-in asks it again of the same file; but 164 FR-005's notice comes at the Read tool, and builders read by the
  shell, and 467 T23 made the two readings alike and left both asking. 0.38 calls a builder were refused over 355 builders, 0.45 over 29 small tasks. Telling builders of the comment beforehand; or leaving the reason to the hand-in, which asks it anyway (519 T64).
- **Taken**: the second, `builders_source_at_hand_in`, for the sources under `rust/guard/` alone. Of the 144 refused commands kept in the
  transcripts, asked again of the changed guard on 2026-12-27, 97 pass and 47 are still refused, most for the Makefile and its pieces.
  It narrows the round arbiter's ruling `ask:449-guard-sources-held` (449 T229) for a builder's trees: that ruling held the sources so that
  no edit weakens a guard unsaid, a week before the hand-in began to refuse one with no reason (451 T394, 2026-11-26).
- **Rejected**: telling them beforehand: the card and the notice of a Read say it already, and 85 of 143 refused commands were sent again
  with nothing but the comment added. Freeing the Makefile's pieces too: a recipe acts in the tree at once, and its comment hazards are
  looked for at the edit.
- **Reopens**: a guard's source found changed on `develop` by a commit with no reason; or hooks that run a builder's own guards.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2220-builder-turns/results.md`.

## 2026-12-27: a guard file named from where the shell stands (S2109)

- **Weighed**: a further attempt after 449 T227 and S2099, not enough because of a plain bug: a command's writes are looked into only where its
  text holds part of a guard file's path, and `sed -i .. command_rules/src/lib.rs` run from `rust/guard` holds none. S2099 left it, since
  a Python program that stands among the sources was refused for a word such as `','`, read as a file there. The directory read alone,
  or the misreading mended with it.
- **Taken**: the second, `shell_route`: a command that starts in `rust/guard`, or goes to it, is looked into; a program there is judged by the
  files it names, a word with no extension being none, and no longer by the directory it stands in. Of 5,637 commands of a week that
  start there, go there or run a program after a `cd`, 8 are newly refused, each a guard file's write, and 6 are freed, none of them one.
- **Rejected**: the directory alone: it also refused programs that only move a test, or list files.
- **Reopens**: a guard file written from inside `rust/guard` that this reading let through, a path the program takes from its arguments
  apart; or, of its refusals there, more than 1 in 10 of commands that write no guard file.

## 2026-12-27: a path joined from pieces in Perl, Ruby or Node (S2114)

- **Weighed**: a further attempt after 449 T227, 451 T87, S1399, S2173 and S2099, not enough because the rule was too loose: S2099 taught the
  reading Python's joins alone, and left these three languages said and filed. A reader of joins for each language; the program written in Python's spelling
  and given to the one reader there is; or S1399's look after the command alone.
- **Taken**: the second, `shell_route`: Perl's `.` and `"$G/x"`, Ruby's `"#{G}/x"`, Node's template strings, `+` and the calls that join a path. Of
  3,552 commands of a week that run one of the three, none is newly refused, and no verdict changed.
- **Rejected**: a reader for each: three more copies of one rule to keep alike. S1399's look alone: it tells of a write already made.
- **Reopens**: a guard file written by such a program through a join that this reading let through; or a refusal of one that writes none.

## 2026-12-28: a guard file's path made from a template (S2113)

- **Weighed**: a further attempt after 449 T227, 451 T87, S1399, S2173 and S2099, not enough because the rule was too loose: S2099 read the joins
  it had seen, and left aside a path made by `%` or `.format`, which passed with no reason given. The template read as an f-string's pieces, or
  left to S1399's look after the command.
- **Taken**: the first, `shell_route`: the template's texts, with the value put in each place, or a computed piece where the program does
  not spell it. A template in a name, a parameter or a list is each one the program binds to that name, else each it holds. As for a
  join, a computed piece counts only where it reaches a write. Of 4,362 program texts holding a `%` or a `.format` in a week of commands
  (measured 2026-12-28) none is newly refused, and the 337 that named a guard file name one still.
  One correct write that S2099's reading refused passes now: `f'rust/gate/crates/{c}/src/lib.rs'` in a program that holds `'rust/guard/'`,
  which was tried in the open place though it starts the path over.
- **Rejected**: the look alone: it tells of a write already made, and this rule stops one.
- **Reopens**: a guard file written by a Python program through a template that this reading let through; or a program refused for a
  template's path that it does not write.

## 2026-12-28: a sweep whose files a search lists is judged by what it changed (S1918)

- **Weighed**: a further attempt after 449 T227, S1399, S1760 and S2173, not enough because the first and the third read a file's name in
  the command, and the look of the other two was left only by a command that starts a script. On 2026-12-26 a `sed -i` over `$(git grep -l ..)` rewrote two
  files of `scripts/make/` with no reason asked. Refusing such a sweep, looking after it, or a stated limit with the hand-in behind it.
- **Taken**: the second, `script_judged_after`: `sed -i`, and any other writer whose files come from a variable, `xargs` or `find`, leaves
  the mark a script does.
- **Rejected**: refusing: before it runs nobody knows which files a sweep meets. The limit: the hand-in asks one reason for the whole
  commit, so it does not say that a sweep reached a guard file.
- **Reopens**: a guard file written by a command and not told, in a tree the look went to; or tellings of a file that a `make` target in
  the same command wrote.

## 2026-12-28: a program that can change no file writes no guard file (S2340)

- **Weighed**: a further attempt after 451 T75, 451 T118, 467 T11, 467 T17, 470 T23 and S1330, not enough because the first five each named one
  use of a literal that is a read, and S1330 asked where a program's writes land, which helps no program whose writer is only a word it
  prints or a git of its own. S862's `count.py` read a log, counted and printed; the word `moved` in its text and its git wrapper made it a
  writer, and each make file it named counted as written. Those two forms taken out of the one question the walk asks (`only_reads`), or a
  question of its own for this guard.
- **Taken**: the second, `shell_route`: `changes_files` seeks the same writers in a program's code and not in its texts or comments, and
  passes over a git of its own where no text of it opens with a git command that rewrites the tree. A program not wholly seen may
  change a file. Of 824 refusals of commands naming python from 2026-12-21 to 2026-12-27 judged again, 10 pass, and all 10 only read.
- **Rejected**: changing `only_reads`: it also places writes for the guards of the mirror and the clone, where a git's writes count.
- **Reopens**: a guard file written by a Python program that this reading let through; or a refusal of one that only reads.

## 2026-12-28: a guard file named in the text of a Perl edit (S2055)

- **Weighed**: a further attempt after 451 T87 and S1330, not enough because the first asks only where a named file stands, and the second
  asks where a Python program's writes land, and left a Perl program's every string counted as a file it writes. An edit of a test,
  `perl -pi -e 's|..|put(&root, "Makefile", ..)|' <a test>`, was refused, and since 522 T22 no comment passes it. Asking where a Perl
  program's writes land, or whether it can write a file at all.
- **Taken**: the second, `shell_route`: a Perl program made only of substitutions, matches and the words of an edit opens no file, so its
  strings are data; the files `-i` writes are the command's arguments, read as before. A call, code run from a string, a pattern or `s///e`,
  and a change of `@ARGV` leave it refused. Of 2,568 commands that run Perl, Ruby or Node, of 2026-12-18 to 2026-12-28, judged by the old
  guard and the new, 8 verdicts changed, each an edit of no guard file; of the 51 still refused, 2 open the guard file they name and 49
  are refused for something else.
- **Rejected**: the first: it needs a reader of Perl's calls, and no wrongly refused command there held one. Ruby and Node are left as they
  were: none of the 2,568 was refused for the text of such a program. A Python program that writes through its own function is S2056's.
- **Reopens**: a guard file written by a Perl program that this reading let through; or a Ruby or Node edit refused for its text.

## 2026-12-28: a program that writes through a function of its own (S2056)

- **Weighed**: a further attempt after S1330, not enough because it left this shape refused on purpose: a path that is a function's
  parameter is spelled at each call, not where it is written. Each call's argument read as the path, or the shape left to its reason.
- **Taken**: the first, `shell_route`: every call's argument must be a path the program spells, and none a guard file. A name bound
  several times is read the same way, each binding a path. A path joined around a parameter is no longer guessed from the program's other
  literals once every write is placed. Of 340 refusals of commands naming python, 8 pass, and none of the 8 writes a guard file that owes
  a reason; of 1,401 other programs none is newly refused.
- **Rejected**: following a call by a loop's name, a star, a default or `map`: what it hands is not spelled, and such a write could land on
  the file named.
- **Reopens**: a guard file written by a Python program through its own function that this reading let through.

## 2026-12-28: a guard file reached through its directory (S2091)

- **Weighed**: a further attempt after 449 T227, not enough because it judged the paths a command names, and `rm -r scripts/make` or
  `cp /tmp/rust.mk scripts/make/` names a directory. S1918 and S1399 look only after a script or a search. One more pattern for the
  guards' directories, or the files behind any directory asked for, as S1466 and S2075 do for a README.
- **Taken**: the second, `shell_route`: the README guard's reading serves both, each guard saying which files it seeks. The comment passes
  it as it passes a write by name, and never for the root Makefile and its pieces. Git's `rm`, `mv`, `clean`, `restore`, `merge-file` and
  `checkout` of another commit's file are read too, by the file's name as well; a permit for each file passes them, since the Edit tool can
  neither remove nor rename one. Of 11,845 commands of a week that
  run one of these tools, 1 is newly refused, a copy of `*.mk` into `scripts/make/`, and none that reaches no guard file. Of 2,291 git commands
  2 are newly refused, both reaching guard files; 14 that took a side of a merge conflict were too at first, and pass.
  An archive unpacked (`tar -xf x.tar -C scripts/make`) or a patch leaves the mark of `script_judged_after`, which now goes by a file's
  change time as well as its date.
- **Rejected**: git's commands in a task of their own: `git rm -r scripts/make` loses the same files. Listing an archive's or a patch's
  files beforehand: another program often makes it in the same command. What a merge or a stash brings: its reason was asked when the
  change was made. A pattern: it would refuse a directory's
  name whatever lies there, and miss a directory above it (`rm -r scripts`).
- **Reopens**: a guard file taken or put in place through a directory that this reading let through; or a refusal of a command that
  reaches none.

## 2026-12-28: the reason a hand-in asks is told by the builder's checks (S2473)

- **Weighed**: a further attempt after S2220, not enough because it moved the asking to the hand-in, and nothing before
  that says a file is a guard's. 21 hand-ins of 2026-12-28 were refused for it (`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-28/s2473-refused-hand-ins/results.md`).
- **Taken**: `builders_source_at_hand_in`: a green or red `make builder-checks` names the guard files the work changes and the `GUARD=` owed.
- **Rejected**: a more general word in the brief: its hand-in line shows `[GUARD="<why>"]` already, and does not say which files are meant.
- **Reopens**: the files named and the hand-in still refused for want of the reason.

## 2026-12-29: a builder's Makefile is asked its reason at the hand-in too (S2541)

- **Weighed**: a further attempt after S2220 and S2473, not enough because S2220 freed `rust/guard/` alone and left the Makefile's pieces, which
  83 of the 119 commands refused since name; S2473 mended the hand-in's side. Beside that a plain bug, which S2340, S2055 and S2056 passed by, as they read programs alone: the pattern for `sed -i` ran on past
  the end of its line, so a guard file only read on the next line was taken for written. Freeing the pieces; telling builders beforehand once
  more; or a higher line for the figure.
- **Taken**: the first, `builders_source_at_hand_in`, and the pattern stops at its command's end. S2220 kept the pieces held for two reasons.
  A recipe acts at once: so it does under a permit, whose reason is asked and not read by anyone before the next call. Its comments' hazards
  are looked for at the edit: they are now looked for in a shell's command and in the file it leaves
  (`RECIPE_COMMENT_NEVER_RUNS.shell_write_read`). `makefile_permit_only` keeps the marker out there too. 95 of the 119 pass.
- **Rejected**: telling beforehand: S2220 found it said already, to no effect. The hook entries, `scripts/hooks/` and the switches: they act on the session
  itself, and few of the refusals are theirs.
- **Reopens**: a recipe written by a builder's shell that did harm before its hand-in; or a Makefile changed on `develop` by a commit with no reason.
- **Measurements**: `docs/process/GUARD_EDIT_STATES_REASON/measurements/2026-12-29/s2541-shell-refusals/results.md`.

## 2026-12-29: a project's own guards are guard files (532 T63, F532.T63)

- **Weighed**: a first attempt. The guards of the map project are to stand in `rust/maps/guards`, outside `rust/guard/`, and its links lead to guard files already.
- **Taken**: `files_held`: the sources and the manifest of the package that `names.toml` gives as `guards`, its tests free, as for the tools' own.
- **Rejected**: its path in the code: the tools hold no name of the project they work on.
- **Reopens**: a project whose guards stand in more than one folder.
