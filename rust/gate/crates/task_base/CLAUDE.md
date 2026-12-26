# `task_base`: what every task crate reads

It names no other task crate. A file's head comment says how it works and why. Under `src/`:

| open | for |
|---|---|
| `lib.rs` | the git and file helpers |
| `place.rs` | the repository's root and a feature's directory |
| `open_tasks.rs` | a feature's open tasks, read and written whole over `tasks.md` and the tasks that are files |
| `insert.rs` | the text a filing puts into a file, and the form of a task's box line |
| `held.rs` | whether a history holds a commit, by its author's time and subject |
| `history.rs` | the shared branches' histories kept between runs, which those two read |
| `carried.rs` | a batch's fix-up that `make lane-end` carried |
| `lacked.rs` | which of the main checkout's commits `staging` lacks, by content and not by `staging..HEAD` |
| `run_held.rs` | one builder a task, whether the run list or a hand brief started it; and whether a report was written since a start |
| `paperwork_tree.rs` | `make paperwork-tree`, `paperwork-tree-drop`, `paperwork-trees` |
| `testkit.rs` | the repository the task crates' tests stand on |
