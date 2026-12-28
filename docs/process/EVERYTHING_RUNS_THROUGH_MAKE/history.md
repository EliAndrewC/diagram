## The setting that compiles a tool is refused where the tool is unchanged (2026-12-25, S1591)

- **Weighed**: the setting free to any builder, or refused with what to run instead. The GM, 2026-12-25: "Why would a builder ever run the
  compiler directly?! Why should it be **able** to do that? This feels like a hook should stop it with an error and explanation and possible
  workaround, right?"
- **Taken**: `own_build_refused`, which asks the launchers' own test, so the two cannot differ.
- **Rejected**: `GUARD_EDIT_OK` as its escape: the launchers must read the escape too, and a comment reaches no program.
- **Reopens**: a refusal in a tree that had changed the tool.

## Which operations ask (2026-12-26, S1324)

- **Weighed**: a further attempt after feature 127, not enough because nothing enforced the rule: each verb had to ask for itself, and two
  did. Every verb of the gate asking, as the card then read, against those that compile, test or write the project's state.
- **Taken**: the second, `run_under_make`: 158 commands, where two asked before. The condition that reopens the entry of 519 T93 had come
  true: hooks, scripts, agents' contracts and the lane's runner start other verbs with no make above them, on correct work.
- **Rejected**: every verb, which would stop that work; the two alone, since the Rust checks ran bare too, `rust cover` among them, which
  a builder is not to run; an environment value by which a caller says who it is, which any session can set (127 FR-003).
- **Reopens**: an operation on the list found to need a caller with no make above it, or one off it found run bare to go round its target.
- **Measurements**: the bare runs of the gate's wrapper
  - 3,078 Bash calls name it and hold 1,247 runs, 6 of them `rust cover`, 1 `rust lint` and 8 `rust format` (observed 2026-12-26, method:
    the Bash calls of the transcripts changed in the two days before, heredocs taken out, the wrapper searched at a command position; a
    search's own words are counted in a few).

## Every cargo subcommand is refused but a question (2026-12-26, S1341)

- **Weighed**: a further attempt after 444 T17, 451 T295 and 451 T306, not enough because the first listed the subcommands refused, so
  any left out ran, and the others mended only how `cargo` is spelled. More names on that list, against every word after `cargo`; and
  whether a question of cargo is refused too.
- **Taken**: every subcommand, alias and option, `cargo_refused`, so a new one is refused without an edit. The questions that build,
  format and install nothing pass, as asking `rustfmt` its version does: sessions ask them for correct work no make target does, the
  case in which the entry on the close-out (519 T93) reopens.
- **Rejected**: the longer list, which lets through what it leaves out; refusing the questions, which would stop a crate's
  dependencies being read; `cargo update` and `cargo clean` as questions, since one rewrites the lock file and the other deletes a
  build.
- **Reopens**: a passed question found to do harm, `cargo metadata` bringing a stale lock file up to date being the one write known; or
  a refused subcommand found needed for correct work that no make target does.
- **Measurements**: in the transcripts of the 7 days to 2026-12-26, about 26 `cargo metadata`, 21 `cargo --version` or `-V` and 5
  `cargo tree` where a command can start (method: the Bash calls' text searched, quoted text and heredocs left in, so a rough count).

## The suites run an operation under a make of their own (2026-12-27, S2159)

- **Weighed**: a first attempt at a trouble the entry of S1324 brought: a suite is cut loose from the make that started it, so an
  operation called on its fixture was refused, and six suites were red. A make for the call, against a way round the refusal.
- **Taken**: the first, `run_under_make` unchanged: `tests/hooks/under-make.sh` runs the call under a make in the gate's own tree, since
  the operation asks for a make there and not in the fixture's repository.
- **Rejected**: a value in the environment by which a suite says who it is, which any session can set (127 FR-003); a make in the scratch
  repository, which the refusal takes for another project's; a make written into each suite, as review-round-hooks had (S2157).
- **Reopens**: a suite found red on the refusal again.

## A recipe on the command line is a makefile of one's own (2026-12-27, S2161 and S1344)

- **Weighed**: a further attempt after feature 127 and the fault left at the close-out (519 T93), not enough because the rule was too
  loose: it listed three spellings at one place in the call. The cause: the pattern read the words beside `make`, not the options make
  takes. Another spelling on that list, against reading every option of the call as make does; and the refusal in the guard alone,
  against `run_under_make` too.
- **Taken**: the reading, `makefile_own`, in the guard alone: `--eval` and `-E`, a shortened name, a cluster such as `-sf`, a quoted
  option, and any of them after a target or a directory.
- **Rejected**: `run_under_make` refusing `--eval`, which would stop the suites that run an operation under a make of their own
  (S2159); reading `MAKEFILES` and `MAKEFLAGS`, which no session was found using to go round a target.
- **Reopens**: a call of correct work refused that `make -C <directory>` cannot do; or a makefile or recipe handed to make by a way the
  guard does not read.
- **Measurements**: the 82,598 distinct commands naming make in the transcripts changed in the 7 days to 2026-12-27, read by the new code
  - 27 are refused, each with such an option of make's own; 7 of them the old pattern let through, 2 of those running
    `switches map-skip` by `--eval` (method: a throwaway test over the Bash calls' text, every hit read).

## The last two suites under a make of their own (2026-12-28, S1977)

- **Weighed**: a further attempt after S2159, not enough because its search for callers went by the operations' names: `claims record` is
  written with `--root` between its words, `record record-owed --answer` was missed too, and both suites stood red on the refusal.
- **Taken**: `run_under_make` unchanged; both call `under_make`, and every suite of `tests/hooks` was run to find what a search misses.
- **Rejected**: a wider search in place of the run, which finds only the spellings somebody thought of.
- **Reopens**: a suite found red on the refusal again.
- **Measurements**: every suite run once on 2026-12-28 by `make hooks-test SUITE=`: 5 red, 2 of them on the refusal; the 5 green after.

## A recipe that runs unbuilt is still a wrapper (2026-12-28, S2371)

- **Weighed**: a first attempt at a fault S2336 brought: `make switches` opens with `$(UNBUILT)` since, the reader knew a wrapping recipe
  by its first word, and the guard named no target for `l7r.diagram.switches`. The reader passing over the variable, against the recipe
  written another way.
- **Taken**: the first, `entry_point_rewritten` unchanged: the variable is passed over before `$(RUN)` and `$(SWITCH)` alike.
- **Rejected**: the variable taken out of the recipe, which would bring back the search for a build that S2336 took away; passing over any
  variable, which would read a recipe that does something else first as a plain wrapper.
- **Reopens**: a one-line recipe that wraps an entry point and opens with another variable.
- **Measurements**: one of the recipes in `Makefile` and `scripts/make/` opens so, `switches` (method: a grep for `$(RUN)` and `$(SWITCH)`,
  every hit read, 2026-12-28).

## A program's path bound to a name is no run (2026-12-28, S2429)

- **Weighed**: a further attempt after 467 T26, 467 T58 and S1341, not enough because the first two mended one pattern of several: the pattern took any text before a `/` for the
  program's directories, the `CARGO=` of an assignment too, and any word after `cargo` counts since S1341. The cause: each pattern spelled
  "by its path" for itself, and only the one for our binaries left out `=`. That one pattern mended, against all of them.
- **Taken**: `cargo_refused` unchanged; one text for a program's directories, `DIRS` in `rust/guard/shared/base/src/make.rs`, read for
  cargo, rustfmt, python, our binaries, `l7r-gate.sh`, a light tree's refusal and a detached run. The wrappers of a command position and
  the look after a script leave out `=` too.
- **Rejected**: a list of variables such as `CARGO` and `RUSTC`, which would miss the next name.
- **Reopens**: a run missed because a directory in its path holds `=`; or a path that is only an argument or a value refused as a run.
- **Measurements**: the 1,743 distinct Bash calls naming cargo or rustfmt in the transcripts changed in the 2 days to 2026-12-28, read by
  the old patterns and the new
  - 2 change, both from refused to passed, each a path bound to a name; 41 cargo and 3 rustfmt runs are refused by both (method: a
    throwaway test over the calls' text, both changes read).

## A quote inside a quoted title bares none of its words (2026-12-28, S2703)

- **Weighed**: a first attempt at a fault S2161 brought: a `make task-add` was refused for the `-fd` in its own title. `strip_quotes`
  took the `'\''` that puts a quote into a single-quoted word for the end of one string and the start of the next, and S2161 reads every
  word after `make`. The reading mended in `makefile_own` alone, against `strip_quotes` for every guard that reads through it.
- **Taken**: the second, `makefile_own` unchanged: a command's quotes are read as the shell reads them; those inside a string an
  interpreter runs as before, since that text can be a program's, and its own quotes stand escaped.
- **Rejected**: the mend in `makefile_own` alone, which leaves the targets a command runs, and each other refusal, reading a title's words.
- **Reopens**: a call refused for words inside a quoted argument; or a command after a quoted word that a guard no longer sees.
- **Measurements**: the 278,326 distinct Bash calls in the transcripts changed in the 7 days to 2026-12-28, read by both readings
  - 143 are stripped otherwise, and 50 of them get another verdict or other targets: 2 refusals of a mention gone (this one, and a
    bare-binary one), no refusal new, and title words no longer read as targets. 5 real targets the old reading hid are seen (method: a
    throwaway test over the calls' text, each verdict change and each target gained read).

## The guards' own quote scans read a command as the shell does (2026-12-28, S2726)

- **Weighed**: a further attempt after S2703, not enough because it mended `strip_quotes` and `blank_quotes` alone: the guards that call the
  flat scan themselves still took the rest of `'it'\''s'` for code. The cause: one scan, `quoted_spans`, served a shell command and a
  program's text alike. Each caller that reads shell text moved to `shell_quoted_spans`, against changing the flat scan itself.
- **Taken**: the first, `mention_passes` unchanged; a Python `re` call's pattern, a script's strings and the strings inside a run string
  keep the flat scan, being a program's text. The make guard's mask keeps a `-c` string and masks the strings inside it, where it had
  paired the string's closing quote with a later one and blanked the commands between.
- **Rejected**: the flat scan changed for every caller, which would read a program's escaped quotes as the shell does.
- **Reopens**: a guard that refuses, or passes, a command for how it read a quote of the command's own.

