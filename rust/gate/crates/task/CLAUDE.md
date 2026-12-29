# `task`: the command line of the task gate

Thin: it hands a verb on. The work is in the five crates beside it that `rust/gate/CLAUDE.md` lists.

Here, under `src/`:

- `lib.rs`: `cli`, one arm a verb. Start here from a command.
- `project_add.rs`: `make project-add`, over `karo_project::projects`.
- `lane_door.rs`: what a task verb asks of the lane, as the trait `LaneSteps`, answered in `rust/gate/programs/lane/src/lane_steps.rs`.
  No task crate names a lane crate.
