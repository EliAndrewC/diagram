# `task_tick`: a task started, set down and ticked

A file's head comment says how it works and why. Under `src/`:

| open | for |
|---|---|
| `tick.rs` | `make tick`, and the tick a hand-in or a landing asks in process |
| `tick/refusal.rs` | every reason a tick is refused, asked before anything is written |
| `tick/text.rs` | the box ticked in the text, and the boxes under it |
| `tick/briefed.rs` | the review tier the task was briefed at, which the tick follows and not the tier in force |
| `tick/late.rs` | a note folded into a task already in flight, kept open as a box of its own |
| `tick/leaving.rs` | the lookups that leave a feature with its last tick, asked for before it and moved after |
| `tick/carried.rs` | the tasks a hand-in built with its own (`ALSO=`), ticked after it |
| `wording.rs` | the tasks that owe no plan review, because they change wording alone or answer the filing checklist |
| `task_start.rs`, `task_start/bundle.rs` | `make task-start`, for one task or several |
| `plan_hold.rs` | a held feature's tasks refused at their start |
| `task_unstart.rs` | `make task-unstart` |
| `set_down.rs` | `make set-down` |
| `project.rs` | what the project says of the boxes under a task, asked by its list `.settings/project/tasks.toml` (`task_base`'s `project.rs`) |
| `own_split.rs`, `own_split/claims.rs` | which uncommitted files are the task's own, for `make verify` |

Whether a plan section and its review are in order is the `plan` crate's question; `tick/refusal.rs` asks it.
