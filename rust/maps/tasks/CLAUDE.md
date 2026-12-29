# `rust/maps/tasks` - what the map project asks of its own tasks

The map project's program `l7r-maps-tasks`, started for the names that `.settings/project/tasks.toml` lists; no crate of the gate is built on
it. Develop's refresh builds it and keeps it. The gate's side is [`task_tick`](../../gate/crates/task_tick/CLAUDE.md)'s `project.rs`.

| open (under `src/`) | when |
|---|---|
| `start.rs` | a task of a parked stage refused at its start, and the set-down let through where only such tasks are left |
| `phase_sources.rs`, `phase_sources/glob.rs` | `make phase-read`, and the old code held from a task that rebuilds it |
