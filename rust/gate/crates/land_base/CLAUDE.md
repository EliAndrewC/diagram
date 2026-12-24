# `land_base`: what every crate of the landing reads

It names no other landing crate. A file's head comment says how it works and why. Under `src/`:

| open | for |
|---|---|
| `lib.rs` | small helpers: `must` (a git call that has to succeed), `common_dir`, `run_target` |
| `branches.rs` | `advance`, the one function that moves `staging` or `develop`; `make tiers-init` |
| `backup.rs` | the two branches pushed to origin when work has stood too long |
| `tools_look.rs` | the refresh of the shared tools, started when `develop` moves |
| `unfinished.rs` | a cherry-pick, merge, revert or rebase left in progress, refused with the command that finishes it |
| `taken_ids.rs` | a task id on two task lines, or a task line a merge would lose |
| `lay.rs` | one writer's uncommitted change laid onto a text another writer moved |
| `ended_fixup.rs` | the refs of a fix-up whose batch the lane has ended |
| `scratch_tree.rs` | a scratch tree removed with its build directory |
| `testkit.rs` | what the landing crates' tests share |
