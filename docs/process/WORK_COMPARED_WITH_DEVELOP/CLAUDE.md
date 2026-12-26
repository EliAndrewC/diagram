Work starts from `develop` and is compared with it, with `staging` once handed in, and with main only at a landing

- `base_from_helper`: a check or guard that asks what a piece of work changed, or whether it is done, asks one helper for the branch
  and names none itself: `l7r_os::work_base` in a guard, `l7r_gate_core::delta_base` in a gate's check, `scripts/gates/work-range.sh`
  in a script. The answer is `develop`; main only where the repository has no `develop`. `main_name_refused` alone enforces
  this: nothing refuses another branch named, or a file outside its directories.
- `handed_in_from_staging`: the checks of a filing, a hand-in or a close-out read their delta from what `staging` lacks: the caller
  names that commit in `L7R_DELTA_BASE`. A name that resolves to no commit narrows nothing.
- `landing_from_main`: what lands on main is judged against main, everything it lacks: the landing hands `L7R_DELTA_BASE` empty. Unset
  is no landing.
- `main_name_refused`: `check tree-scans` (`make static`) refuses a source under `rust/gate`, `rust/guard` or `scripts` that names main
  to git. Instead: ask the helper. A file that must read main takes a row with its reason in `LISTED` (`main_refs.rs`), its one
  escape; a row whose file names main no more is refused too. Comments, prose and tests pass.
- `starts_at_develop`: at the knob `start-base` = `develop`, as it stands, a builder's tree starts at `develop`'s tip and asks nothing
  of main. `make tiers` refuses it beside `hand-in-base` = `origin`, with no escape. Instead: set `hand-in-base` =
  `staged` before `start-base` = `develop`, and `start-base` = `origin` before `hand-in-base` = `origin`.
- `staging_start`: the tree starts at `staging`'s tip instead where the task needs what `staging` alone holds: its line is
  `[blocking]`, or names such a commit or a task whose hand-in is one; its queue entry or its brief's `WAITS=` waits on such a task; a
  hand-in of its own feature there changed a crate its queue entry names; its own build half's hand-in is
  there; it is among the first of `make prioritize`; or it is a close-out's fix round.
- `light_waits_for_build`: a light builder's task that waits on a hand-in to the tools (its header, line, queue entry or `WAITS=` says so,
  or it names a make target `staging` alone holds) is passed over, and refused by `make builder-brief`, until the tools' shared build holds
  that hand-in, wherever its tree starts. Never held: `[blocking]` work, a lane repair, a Rust builder's task. No escape. Instead: take a
  wait that no longer holds out of the task's line.

Owners: a started task's hold on a landing, read against `develop` too, is `LANDING_TAKES_FINISHED_WORK.active_task_holds`'s; how many
prioritized names count as the first, `BUILDER_SCHEDULING_POLICY.first_at_every_wait`'s.
