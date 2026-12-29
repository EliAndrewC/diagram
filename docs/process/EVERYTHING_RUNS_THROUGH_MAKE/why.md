An expensive run is started by habit, by whichever command comes to hand: a session told to take the cheap check four times started
the slow one by a route no guard covered, each time in the belief that it was being careful. A make target is the one place where a
run can first ask whether a cheaper one would do, so every way round the targets is closed. The aim is not that a bypass be
impossible, but that none can pass for care: what is left is an edit that shows in a diff.

- `run_by_target`: it covers every operation, cheap ones too, since a session that finds one command free reaches for it when the
  next is gated. It is judged on the command before it runs, so that no time is spent, and it stops at the project's own
  operations: git, reading a file, a hook's own suite, a script under `scripts/` and a one-line Python program pass. Why it stops
  there, no source explains. pytest passes: no target runs it any more.
- `entry_point_rewritten`: where the target can be worked out from the command, a refusal costs a round trip and teaches no more than
  the notice does. The table is read from the Makefile of the tree the command runs in, at the time of the call, never kept by hand,
  so a target added or removed needs no edit here. It stops at recipes of one line, since a longer one does more than the entry point
  did (a check run first, a prompt), and at arguments that lie on the recipe word for word, a quoted one not being read. Instead,
  after either refusal: `make <target>`, `make help` listing the targets. The second refusal names the target that cannot carry the
  arguments, or the quoted argument. What to run where no target does the module's work, no source explains. The rest of the
  command, a pipe or a redirect, is kept. The switches are the one module still wrapped.
- `cargo_refused`: through make the project's lints and its shared target directory are the ones used. Instead: `make rust-test`,
  `make static`, `make format FILE=<path>` or `make format CRATE=<dir>`. A bare `rustfmt` follows a file's `mod` children and
  rewrites them too, so it touches files nobody named; asking its version or its help formats nothing and passes. cargo is read by its
  path, behind a backslash and behind `command`, `exec`, `sudo` or `builtin`, and `rustfmt` also where `xargs` or `find -exec` runs
  it; a name the shell builds, such as `$(which cargo)`, is not read. A path bound to a name, as in `CARGO=/x/cargo $exe`, runs nothing
  and passes, `$exe` being what is read. Of cargo, `metadata`, `tree`, `pkgid`,
  `locate-project`, `version`, `help` and `--list` pass: they build, format and install nothing, and no make target answers them.
- `own_build_refused`: the setting starts the compiler as a bare cargo does, for a tool the task does not change. The launchers' own test is
  asked, so one that changed the tool is let through. A setting exported in a script the guard does not see, and the launchers pass it over.
- `binary_refused`: when the tools moved from Python to Rust, their binaries became entry points as the modules had been. Instead: the
  target, `make hooks-test` for the guards' binary, `make hamlet SPEC=<spec.json>` for a hamlet. The wrappers (`scripts/gates/karo-gate.sh`,
  `scripts/hooks/karo-guard.sh`) pass, since they build and drive the binary as a target does. The binary's path given to `stat` or
  `test`, or bound to a name, runs nothing; the name run as a command is the binary run. The gate's
  programs for each area (`karo-gate-land` and its like) are known by the form of their names and the others by a list; a test holds
  both to the programs the workspace builds, since a program added later was once left off and ran unrefused.
- `makefile_own`: a makefile of two lines is enough to put a make above any command, and `--eval` needs no file at all: the recipe is
  one argument, and the process tree then shows a make of this repository. The guard refuses the option whatever file it names, the
  project's own needing none. Instead: `make <target>` from the repository's root; for an experiment on a scratch makefile, `make -C
  <its directory>`, which passes because the refusals on record were experiments on a scratch makefile, and it runs them legally.
  `run_under_make` still refuses an operation started by a make standing outside this repository. An option of another command whose
  output the call takes, as in `FROM=$(readlink -f <path>)`, is not make's and passes. A suite's own `--eval` passes too, since the guard reads the
  session's command and not the script it starts: `tests/hooks/under-make.sh` rests on that, so `run_under_make` does not refuse the
  option. A makefile or an option handed over in `MAKEFILES` or `MAKEFLAGS` is not read: no session was found doing it.
- `prompt_answered`: the prompt before a costly run cancels unless it is answered, and that default is the whole mechanism; an
  override written beforehand skips it. It covers these three names, beside a make call or before one; why these three and no
  other override, no source explains. `echo REF_OK=1` passes. The full run's own recipe refuses `REF_WHY` again where no terminal
  is attached, since a run in the background cannot be asked.
- `variable_once`: make keeps the last of two values and says nothing, so a check covers less than it was asked to. It is judged
  within one make call, two calls in one command each having their own. Which variables matter the guard does not ask.
- `mention_passes`: quoted strings and heredoc bodies are blanked before the command is read, and a name counts only where the shell
  would run it: the refusals of correct work these rules drew were mentions read as runs. The three names of
  `prompt_answered` are the exception: unquoted, they are matched anywhere in a command that also runs make, so
  `echo REF_OK=1; make quick` is refused though the name is only echo's argument; why a mention of these is refused beside a make
  call, no source explains.
- `run_under_make`: the guard on the command sees only a session's shell; a script or another program starts an operation unseen
  by it. The process tree is read. The make found must stand in this repository and name no makefile outside it, since a make
  running a foreign makefile would otherwise pass the tree reading; one inside passes, unlike under `makefile_own`, which reads
  the words alone. A shell, a wrapper or a nested make between the two changes nothing. It has no escape; run the target it names.
  The operations stand in one list, `OPERATIONS`, each with its target, and tests hold every verb of the gate, each form of it that
  a recipe runs and each command of the Rust checks to that list or to one that says why it asks nothing: over two days to 2026-12-26 sessions ran the gate's commands through the wrapper some 1,200
  times, nearly all of them checks and lookups that an agent's contract names, and the lane's runner files its tasks with no make above it.
- `fault_escaped`: it is for a fault of the guard, not for a run wanted sooner. It is logged with its reason, since an unlogged
  escape looks the same as a command that broke no rule. `GUARD_EDIT_OK: <rule> <reason>` stands in the command, as a trailing comment,
  the reason two words and eight characters or more, a bar reasoned from examples and not measured; a bare token is refused. It is
  the guard-file escape's own token, so the reason names the rule it passes: without that, a comment written for a file edit let a
  cargo beside it through, and the log could not say which rule an escape passed. It does not open `run_under_make`, which
  reads no command.
- `shell_guard_write`: the guard that reads every shell command is this one, so the refusal stands here and its rule there
  (`docs/process/GUARD_EDIT_STATES_REASON/`).
