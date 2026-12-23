# T06: what the task and plan crates' sweep sends to the modules' comments

Load this file when: you do T78, which puts these into the modules. No account was cut that a comment lacks. These are comments the sweep found
untrue on 2026-12-22, each with what is true. All under `rust/gate/crates/` but where said.

1. **`task_add/src/task_add.rs`**, head, "BEFORE ANY OF IT the tick's archive step runs ([`crate::tick::archived`], 484 T59) ...", to "the
   ratchet's (FR-009)": undone by 477 T588. True: a filing writes the box and the section alone; the writer onto `staging` archives and rolls
   over after its merge (the comment "ONE WRITER" in the same file, line 511). The comment over `cli_kind_wrote` (line 122) says "each record its
   archive step changed" for the same step; `task_add/wrote.rs` has it right.
   **T78: placed, both comments.**
2. **`task_tree/src/builder_tree/env.rs`**, over `lock_tries`: "a command waits its turn on the registry before taking a dead holder's". True since
   477 T195 (`turn.rs`): after so many tenths of a second the wait is said on stderr and goes on; no turn is taken.
   **T78: placed.**
3. **`task_tree/src/builder_tree.rs`**, head, at `drop <tree>`: "the ONE way a pool tree and its cache are removed but for the layout migration's
   rollback". Since 494 T61 `shed.rs` also drops the free clean trees past the pool's count.
   **T78: placed.**
4. **`task/src/lane_door.rs`** and **`land/src/lane_door.rs`**, heads, and **`rust/gate/programs/common/src/lane_ask.rs`**, head:
   `rust/gate/src/lane_steps.rs`. The file is `rust/gate/programs/lane/src/lane_steps.rs` since 499 T38.
   **T78: placed, all three.**
5. **`task_brief/src/builder_done.rs`**, head, step 4: the commit written "under `refs/l7r/done/<feature>-<task>`, one ref a task". At the
   setting `hand-in-ref` `branch`, in force since 2026-12-05, it is kept on the handout's task branch, and only an `ALSO=` task keeps a done ref
   (`keep_refs`, same file).
   **T78: placed.**
6. **`task/src/lib.rs`**, the comment over `cli`: its list of verbs lacks `task-move`, `paperwork-tree`, `pool-run` and `prioritize`, all arms of
   the function.
   **T78: placed.**
7. **`task/Cargo.toml`**, head: why the crate stands by itself ("the tick asks the plan gate ... and the work budget's sources"). That is
   `task_tick` since 497 T92; `task` is the command line alone.
   **T78: placed; the reason the crate stood by itself went to `task_tick/Cargo.toml`, whose dependencies bear it out.**
