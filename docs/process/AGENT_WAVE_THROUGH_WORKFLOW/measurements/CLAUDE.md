- `results/<run>/commands.sh`, run from the repository root: over the span of the last 200 landed tasks on `develop` (`N=` for
  another count), the waves launched by hand that the guard refused, by agent type, the headless ones it passed, and the Workflow
  guard's refusals by kind, read from `make guard-log`. Launches of one type less than 10 seconds apart are one wave. The log names no
  task, so the waves are an upper bound on the tasks that launched one. A wave passed on `WAVE_OK` is not logged, so it is not counted.
- `2026-11-27/`: the two measurements behind `wave_dispatch_waits`, the unapplied marks of a wave's dispatches and the cost of an
  unbounded wait.
