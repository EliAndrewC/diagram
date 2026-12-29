## 2026-12-29: the forms a program spells a command in that were not read (S2810)

- **Weighed**: a further attempt after 449 T227, S1399, S1760, S1918, S2056, S2091, S2099, S2109, S2113, S2114, S2173, S2797 and S2801, not
  enough because of a plain bug: S2801 read a name bound once and the `subprocess` and `os.system` calls, the earlier ones asked literals or
  looked only after the write. Reading more forms, or refusing what a program's command does not spell.
- **Taken**: the first, `shell_route`: a `for`'s words (`enumerate` and `zip` too), `os.exec*`, `os.spawn*`, `posix_spawn`, `asyncio` and `pty`
  runners, `.format`, `%`, `join`, `shlex.join`, a name's every reaching binding and an f-string's expression. `gate-write-hooks` asks the same
  commands what it asks a shell's (`GATE_PREFLIGHT_FIRST.write_held_while_gated`).
- **Rejected**: refusing the unread: a command built from data a program reads would be refused in correct work.
- **Reopens**: a guard file written, or a gated tree changed, by a command a Python program spells that this reading let through; or a refusal
  of one that does neither.
- **Measurements**: `docs/process/GUARD_EDIT_STATES_REASON/measurements/2026-12-29/s2810-forms/results.md`.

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

## 2026-12-29: loops side by side are not multiplied together (S2811)

- **Weighed**: a first attempt at the time of a reading. One past command of 19,525 characters got no answer in 240 s: each `for` loop's
  words were read in every combination with every other loop's. Combine only loops one inside another, or cap the readings.
- **Taken**: the first, `shell_route`: a loop is read again only for the loops between its `do` and `done`, and a loop in a heredoc stored
  in a data file under `/tmp` is not read as the shell's. A loop done keeps its last word in the readings after
  it. That command answers in 0.8 s on a debug build at load 33.
- **Rejected**: a cap: what it left unread would pass or be refused unseen.
- **Reopens**: a guard file written through two loops' variables that this let through, or another past command the guard takes over 10 s on.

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

## 2026-12-29: the libraries a project's guards judge by are guard files (F532.T81)

- **Weighed**: a further attempt after F532.T63, not enough because the rule was too loose: it held the one package of the project's guards, and its `Reopens` came true. F532.T65, F532.T90 and F532.T91 took libraries those guards refuse by out of `rust/guard/`, and F532.T81 takes three modules more.
- **Taken**: `files_held`: the sources and manifests of the folders that `names.toml` lists as `guard-libraries`. A test of `rust/maps/guards` holds each library of `rust/maps` in its manifest to that list. The shell's route reads the same folders.
- **Rejected**: the three modules inside `rust/maps/guards`: the project's tasks and checks would be built on its guards.
- **Reopens**: an edit that loosened a guard's rule in a file that asked no reason.
