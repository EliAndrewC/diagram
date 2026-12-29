Every engine run, check and tool is started through its make target

- `run_by_target`: an operation is started by its `make` target, never by its entry point, a bare cargo or a binary. A command that
  goes round the target is refused before it runs, and the refusal names what to run instead.
- `entry_point_rewritten`: `python3 -m l7r.diagram.<module>` becomes the target whose one-line recipe wraps it, and the session is
  told; one no target wraps, or whose arguments the recipe cannot carry, is refused, the first naming what is wrapped.
- `cargo_refused`: a bare `cargo`, whatever its subcommand, and a bare `rustfmt`, is refused. A question that builds nothing, such as
  `cargo metadata`, `cargo tree` or `cargo --version`, passes.
- `own_build_refused`: `KARO_GATE_OWN_BUILD=` or `KARO_GUARD_OWN_BUILD=`, which compile a tree's own tool, typed in a builder's tree whose task has
  not changed that tool's code. `OWN_BUILD_OK="<reason>"` before the command passes it.
- `binary_refused`: a Rust binary of the project run by its path, or by a name bound to it. The wrapper scripts pass.
- `makefile_own`: a `make` given a makefile (`-f`, `--file`, `--makefile`) or a recipe (`-E`, `--eval`) on its command line, wherever
  in the call the option stands, is refused. `make -C <directory>` passes.
- `prompt_answered`: `REF_OK=`, `REF_WHY=` or `GATE_OK=` given with a make call is refused. Run the target without it and answer its
  prompt.
- `variable_once`: one variable set twice in one make call is refused. Give one quoted list, `Q="<a> <b>"`, or one call a value.
- `mention_passes`: a command that only names one of these, in a quoted string, a heredoc or an argument, is no run. Except: an
  unquoted `REF_OK=`, `REF_WHY=` or `GATE_OK=` anywhere in a command that also runs make is refused.
- `run_under_make`: an operation itself refuses, exit 2, when no make of this repository stands above it in the process tree. An operation
  here compiles or tests the tree, or writes the project's own state. A gate command that a hook, a script, the lane's runner or an
  agent's contract starts without make passes, as does one that only answers a question.
- `fault_escaped`: `GUARD_EDIT_OK: <rule> <reason>` in the command passes a refusal that fired on correct work, and is logged. `<rule>`
  is the name the refusal prints, such as `bare-cargo`; a comment that names no rule passes a guard-file write alone.
- `shell_guard_write`: a guard file written from a shell is `GUARD_EDIT_STATES_REASON`'s; the same guard refuses it.
