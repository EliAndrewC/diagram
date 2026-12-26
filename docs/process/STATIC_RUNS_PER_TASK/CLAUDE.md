A task runs `make static` at most twice between its landings; its crates' own checks are the edit loop

The rules, held by the static-runs guard (`rust/guard/command_rules/src/guards/static_runs_hooks.rs`):

- `third_run_refused`: past `STATIC_RUNS_A_TASK` runs (2, a GUESS) the next `make static` is refused, naming `make crate-checks` for the
  crates the task changed. Instead: iterate with that, then `make static` once at the end. Escape: `STATIC_OK="<reason>"`.
- `whole_task_counted`: every session's and agent's run counts to its task, a bundle's to its first task; a call filed
  under no task passes, recorded.
- `reached_runs_counted`: only a run that reached `make static` counts; `make closing-checks`, which runs it, is one run.
- `count_from_landing`: the count restarts at a landing of the task that went out, and at nothing else.
- `bare_closing_refused`: `make closing-checks` with no `T=` is refused. Instead: `make closing-checks T=<task> F=<feature>`. Escape:
  `CLOSING_BARE_OK="<reason>"`.
- `foreground_closing_refused`: a foreground `make static`, `make hooks-test` or `make closing-checks` is refused, but for a builder with
  no plan section to write. One suite (`make hooks-test SUITE=<guard>`) and a dry run (`make -n`) pass. Instead:
  `run_in_background: true`. Escape: `FOREGROUND_OK="<reason>"`.
- `closing_order_told`: a `make decide` whose caller has started no check since its last code edit not landed is told to start one and
  write while it runs; a notice, never a refusal.
