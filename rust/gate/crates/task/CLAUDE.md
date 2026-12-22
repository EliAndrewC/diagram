# `task`: the command line of the task gate

Thin: it hands a verb on. The work is in five crates beside it, each with its own `CLAUDE.md`:

| crate | what is there |
|---|---|
| `task_add` | a task filed, moved to another feature, tagged or withdrawn: `make task-add`, `task-move`, `task-tag`, `task-withdraw` |
| `task_brief` | a builder briefed, the queue and the run list it is picked from, and its hand-in's commit: `make builder-brief`, `builder-next`, `pool-run`, `builder-done` |
| `task_tree` | the builders' pool of worktrees: `make builder-tree`, `builder-trees`, `builder-tree-release` |
| `task_tick` | a task started, set down and ticked: `make task-start`, `set-down`, `tick` |
| `task_base` | what they all read: git and file helpers, a feature's open tasks, a paperwork dispatch's tree |

Here, under `src/`:

- `lib.rs`: `cli`, one arm a verb. Start here from a command.
- `lane_door.rs`: what a task verb asks of the lane, as the trait `LaneSteps`, answered in `rust/gate/programs/lane/src/lane_steps.rs`.
  No task crate names a lane crate.
