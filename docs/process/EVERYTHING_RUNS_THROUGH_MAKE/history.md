## Every operation behind its make target (2026-08-24, feature 127)

- **Weighed**: gating the commands seen misused, against every operation; and what tells an operation that make started it: its parent
  process, an environment variable make exports, the makefile's own hash or `MAKEFILE_LIST`, or the process tree with the make's
  directory and makefile (127 research R1 and R2, spec FR-001 to FR-008).
- **Taken**: every operation, refused twice over, on the command before it runs (`run_by_target`, `makefile_own`,
  `prompt_answered`, `mention_passes`) and in the operation itself by the process tree (`run_under_make`). A bare tree reading passed
  `make -f /tmp/evil.mk`, so the make's directory and makefile are read too.
- **Rejected**: the parent alone, since make runs a recipe through `sh` and every recipe would be refused; an environment value,
  which the session being guarded can set (the GM's ruling, 127 gm-request.md); the makefile's hash, which breaks at each honest edit.
- **Reopens**: a route round the targets the command and the process tree both miss.

## The escape leaves its reason (2026-08-30, 170 T04)

- **Weighed**: the escape passing in silence, as it did, against a line in the guard log with its reason.
- **Taken**: the line and the reason, `fault_escaped`: an escape gave the same verdict as a command that broke no rule, so no
  count of the firings held it (169 research R13).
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
- **Taken**: the refusal, `variable_once`, after `Q=0018 Q=0027` checked 0027 alone and a review of the stale 0018 was thrown away.
- **Reopens**: a target that means to be given one variable twice.

## cargo is an entry point too (2026-10-30, 444 T17)

- **Weighed**: the engine's Rust crates built and tested by a bare cargo, against by make as the Python was.
- **Taken**: make, `cargo_refused`, with `make rust-test` its form. Later a `\cargo` was read as cargo (451 T306).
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

## A path named is no run (2026-12-02, 467 T26 and T58)

- **Weighed**: reading any path that ends in a binary's name as its run, against asking whether the shell runs it.
- **Taken**: the second, `mention_passes`, after a loop that read the binaries' file times was refused; a name bound to the path and
  then run stays refused, `binary_refused`.
- **Rejected**: letting every bound name through, which would open `b=<binary>; $b`.
- **Reopens**: a mention refused, or a run let through as a mention.

## The conversion: the rules named, two faults found (2026-12-24, 519 T93)

- **Weighed**: the card saying what the code does today, against the decision as it was made; and whether the shell's write of a guard
  file is a rule here.
- **Taken**: the decision as made. The code falls short of it twice, and each is filed: the gate's area programs and `l7r-pool` run
  unrefused (522 T33, `binary_refused`), and two operations alone ask whether make started them (522 T34, `run_under_make`). The
  shell's write is pointed to its owner, `shell_guard_write`.
- **Rejected**: today's reach of either check written as the rule: no ruling narrowed it.
- **Reopens**: either fault closed by a ruling that narrows its rule.
- **Measurements**: the guard's firings by case
  - `2026-12-24T06-09-20Z`: since 2026-11-23, 573 refusals under these rules, 409 of them a bare cargo and 124 a binary, and no rewrite; over the last
    50 landed tasks, 2, one of each
