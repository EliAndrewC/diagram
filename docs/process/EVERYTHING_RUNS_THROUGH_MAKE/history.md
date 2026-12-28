## Every operation behind its make target (2026-08-24, feature 127)

- **Weighed**: gating the commands seen misused, against every operation; and what tells an operation that make started it: its parent
  process, an environment variable make exports, the makefile's own hash or `MAKEFILE_LIST`, or the process tree with the make's
  directory and makefile (127 research R1 and R2, spec FR-001 to FR-008).
- **Taken**: every operation, refused twice over, on the command before it runs (`run_by_target`, `makefile_own`,
  `prompt_answered`, `mention_passes`) and in the operation itself by the process tree (`run_under_make`), which reads the
  make's directory and makefile too: a bare tree reading passed `make -f /tmp/evil.mk`.
- **Rejected**: the parent alone, since make runs a recipe through `sh` and every recipe would be refused; an environment value,
  which the session being guarded can set (the GM's ruling, 127 gm-request.md); the makefile's hash, which breaks at each honest edit.
- **Reopens**: a route round the targets the command and the process tree both miss.

## The escape leaves its reason (2026-08-30, 170 T04)

- **Weighed**: the escape passing in silence, as it did, against a line in the guard log with its reason.
- **Taken**: the line and the reason, `fault_escaped` (169 research R13).
- **Reopens**: an escape found that the log does not hold.

## A refusal that knows the answer gives it (2026-09-07, feature 212)

- **Weighed**: refusing every entry point, against rewriting the ones whose target is certain; a table kept by hand, against one
  derived from the Makefile (212 spec FR-002). The other refusals were read for the same change (212 research R1).
- **Taken**: the rewrite with a notice, the table derived, `entry_point_rewritten`. 4 of the 29 entry-point refusals on record had a
  wrapping target.
- **Rejected**: a rewrite of an override, since its prompt is there for a person to answer; one of a foreign makefile, since that
  is the known route past every guard, and a scratch one runs by `make -C`.
- **Reopens**: a rewrite that ran something other than what the command meant.

## One variable, one value (2026-10-18, 385 T61)

- **Weighed**: leaving make's silence about a doubled variable, against a refusal, the round arbiter's fix (385 plan D80).
- **Taken**: the refusal, `variable_once`.
- **Reopens**: a target that means to be given one variable twice.

## cargo is an entry point too (2026-10-30, 444 T17)

- **Weighed**: whether the make-only guard's rule carries over to the Rust phases, where each Python check was sorted as one for
  one, partial, rewritten, replaced or dropped (444 request.md, section 7).
- **Taken**: one for one: the guard also refuses a bare `cargo`, the Rust form of a bare pytest, `cargo_refused`, with
  `make rust-test` its form (commit 20ee52d00b).
- **Reopens**: a cargo command a builder needs that no target runs.

## The binaries that replaced the Python (2026-11-08, 449 T028)

- **Weighed**: the guard left on the Python modules while their Rust replacements ran free, against covering the binaries as well
  (449 FR-005).
- **Taken**: covered, `binary_refused`, the wrapper scripts let through.
- **Reopens**: a binary of the project added.

## pytest leaves (2026-11-19, 449 T213)

- **Weighed**: whether a bare pytest is still refused, and a targeted one rewritten (212's), once no target runs pytest.
- **Taken**: neither; `run_by_target` has no target to send it to.
- **Reopens**: Python tests in the project again.

## The Python's own check leaves with it (2026-11-19, 449 T222)

- **Weighed**: the check inside an operation, kept in the Python and in the gate's Rust side by side while both ran, each for its
  own process.
- **Taken**: the Rust's alone once the last Python caller had gone, `run_under_make`.
- **Reopens**: an operation in another language.

## A bare rustfmt (2026-11-20, 451 T33)

- **Weighed**: leaving a bare `rustfmt` free, as builders used it when `make format` rewrote every crate, against refusing it once
  `make format` took one file or one crate (451 T34).
- **Taken**: refused, under `cargo_refused`, its refusal and cargo's naming the narrow forms.
- **Reopens**: a format `make format` cannot narrow to.

## The spellings of cargo that are read (2026-11-26 and -27, 451 T295 and 451 T306)

- **Weighed**: cargo read by its bare name and its path, as 444 T17 built it (commit 20ee52d00b, whose suite refuses
  `~/.cargo/bin/cargo clippy`; 451 T306's task line, which lists the path as unread, differs), against its other spellings too.
- **Taken**: `cargo_refused` behind `command`, `exec`, `sudo` or `builtin` (451 T295, commit fad80877be) and behind a backslash
  (451 T306, commit 083959304c), which had passed. The commits differ from 451 T306's task line, which lists cargo by its path and
  behind those four words as still unread after 451 T295: T306's own test records that both were read by then, and its commit added
  the backslash alone to this guard's cargo pattern.
- **Rejected**: reading a name the shell builds, such as `$GIT` or `$(which git)`, since that means running the shell: a limit
  accepted for every guard, git so named in none of the 71,565 Bash calls of 2026-11-20 to 2026-11-27
  (`rust/guard/guide/04-writing-a-guard.md`).
- **Reopens**: a bare cargo run by a spelling the guard does not read.

## A path named is no run (2026-12-02, 467 T26 and T58)

- **Weighed**: reading any path that ends in a binary's name as its run, against asking whether the shell runs it.
- **Taken**: the second, `mention_passes`, after a loop that read the binaries' file times was refused; a name bound to the path and
  then run stays refused, `binary_refused`.
- **Rejected**: letting every bound name through, which would open `b=<binary>; $b`.
- **Reopens**: a mention refused, or a run let through as a mention.

## The conversion: the rules named, three faults found (2026-12-24, 519 T93)

- **Weighed**: the card saying what the code does today, against the decision as it was made; and whether the shell's write of a guard
  file is a rule here.
- **Taken**: the decision as made. The code falls short of it three times, and each is filed: the gate's area programs and `l7r-pool`
  run unrefused (522 T33, `binary_refused`), two operations alone ask whether make started them (522 T34, `run_under_make`), and
  cargo is refused at nine subcommands alone, any other running unrefused (522 T83, `cargo_refused`). The shell's write is pointed
  to its owner, `shell_guard_write`.
- **Rejected**: today's reach of either check written as the rule: no ruling narrowed it.
- **Reopens**: any of the three faults closed by a ruling that narrows its rule.
- **Measurements**: the guard's firings by case
  - `2026-12-24T06-09-20Z`: since 2026-11-23, 573 refusals under these rules, 409 of them a bare cargo and 124 a binary, and no rewrite; over the last
    50 landed tasks, 2, one of each

## Where the code and the text disagreed at the close-out (519 T93, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `refusal` in `via_make.rs` (522 T34): the refusal itself is right, but only the two `guarded` callers ask it, as why.md admits. `classify_at` in `make_only_hooks.rs` (522 T33): `BINARIES` is a fixed list whose `(?![\w.-])` end shuts out `l7r-gate-land` and its like, and `l7r-pool` is not on it, with no reason recorded. `9. The verification and iteration rules, as ruled` in `part-3.md` (522 T86): line 86 says a bare interpreter reaching an engine entry point "is refused BEFORE it runs", with no word of the rewrite. `classify_at` in `make_only_hooks.rs` (522 T88, `makefile_own`): `FOREIGN` finds `-f` only where nothing but dash options stand between it and `make`, so `make quick -f /tmp/x.mk` and `make -C dir -f /tmp/x.mk` pass, and `names_a_file` misses the attached `-f/tmp/x.mk`. `classify_at` in `make_only_hooks.rs` (522 T88): `CARGO` reads nine subcommands only, with no reason recorded, so `cargo doc`, `cargo install`, `cargo fix` or the alias `cargo t` passes.
- **Taken**: the text stands, as the card has it, and the code is to follow: `run_under_make` (522 T34), `binary_refused` (522 T33), `entry_point_rewritten` (part-3.md's wording, 522 T86), `makefile_own` and `cargo_refused` (522 T88). The cargo fault is the one the conversion entry files as 522 T83; 522 T88 files it again, beside the fault of `makefile_own`.
- **Rejected**: the text brought to the code: it would accept what the faults do: any other gate verb started through the wrapper or by a script runs with no make above it and is not refused; the gate's per-area programs and `l7r-pool` run directly, unrefused; a reader expects a refusal where the command runs as its target; a foreign makefile runs unrefused when its option follows a target or a directory; another cargo subcommand compiles or edits outside make's lints and shared target directory.
- **Reopens**: a gate verb other than ci and switches is found to need a caller with no make above it, such as a hook or the container's launcher, and asking `refusal` there stops that caller's correct work (522 T34); a per-area gate program or `l7r-pool` is found to have a correct use from a session's shell that neither its make target nor its wrapper script can start (522 T33); a wrapped entry point such as `python3 -m l7r.diagram.switches show` is found refused, not rewritten to `make switches` (522 T86); refusing `-f` after a target or after `-C <dir>` is found to stop correct make calls whose later `-f` is another program's option or a target's own argument (522 T88); sessions are found to need a cargo subcommand outside the nine, such as `cargo tree` or `cargo metadata`, for correct work that no make target does (522 T88).

## The programs added since are refused too (2026-12-24, 522 T33)

- **Weighed**: naming the gate's area programs and `l7r-pool` one by one, against reading the area programs by the form of their
  names; and whether anything tells when a later program is missed.
- **Taken**: the form, `l7r-gate-<area>`, with `l7r-pool` named, `binary_refused`; and a test that reads every program from the
  workspace's manifests and runs each past the guard.
- **Rejected**: names alone, which had already fallen behind the split of the gate into its area programs (499 T38); any name that
  opens `l7r-`, which would refuse the launchers.
- **Reopens**: a program of the project whose correct use from a session's shell neither a target nor a wrapper can start.

## An edit's comment passes no run beside it (2026-12-25, 527 T75)

- **Weighed**: `GUARD_EDIT_OK` with any reason passing every rule, against the reason naming the rule it passes. On 2026-12-24 two
  builders ended a file edit with that comment and ran `cargo check --workspace` in the same command. The comment, a permit for the
  edit, was read as the escape for the whole command, and both compiled outside the machine's shared compiler places.
- **Taken**: the name, as the refusal prints it (`bare-cargo`), with a reason beside it, `fault_escaped`; a guard-file write takes the
  comment as before. The run rules read a command without its comments, which run nothing.
- **Rejected**: a plain word such as `cargo` or `rustfmt`, which edits' reasons already hold; a second token, which would leave one
  guard two escapes; no escape for a run, which would leave a faulty refusal with no way past.
- **Reopens**: a rule's name met in the reason of an edit that meant no escape.
- **Measurements**: of 3,292 Bash calls in the transcripts with the comment, 54 also ran a refused form, 36 of them a cargo, 17 a
  rustfmt and 1 a binary (observed 2026-12-25, method: every transcript's Bash calls, their heredocs, quotes and comments taken out,
  the guard's forms searched at a command position).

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
