# `plan_procedure`: the verbs of a procedure task's close-out

A crate of its own because it changes more often than `plan`, on which it builds; only `land_hand_in`, `task_brief` and the program
`karo-gate-rest` build on it. What judges a task by the row written here is `plan`'s `procedure.rs`. In `src/`:

| open | for |
|---|---|
| `procedure.rs` | `karo-gate plan <verb>`: these four verbs, every other handed to `plan::cli` |
| `procedure/close.rs` | `make procedure-close`: the evidence checked, the row written; `RULED=`, an arbiter's waiver; the hand-in's ask of the scope |
| `procedure/close/scope.rs` | which changes the close-out admits, and which commits are the task's |
| `procedure/close/held.rs` | the close-out's own uncommitted work, asked its scope before the row is written |
| `procedure/close/sort.rs` | `make procedure-sort`: a last format run's findings, new ground from old, classed as `close.rs` does |
| `procedure/take.rs` | `make procedure-take`: `staging`'s tip brought into the close-out's tree |
| `procedure/apply.rs` | `make procedure-apply`: a format verdict and its ident's files, before the first edit |
