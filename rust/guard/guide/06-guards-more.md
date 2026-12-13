# `rust/guard/` - the guards, continued

These are further rows of the guard crate's file table for the guards (`src/guards.rs`, `src/guards/`): [`03-guards.md`](03-guards.md)
reached the 20,000-byte bar, so new rows go here (477 T451). The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this
part. A path a row names bare is under `rust/guard/`, not under this `guide/` folder.

| file | look here when |
|---|---|
| `src/guards/coordinator_hooks/archive_merge.rs` | `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` (477 T451): the coordinator's write under `specs/<feature>/archive/` while its tree has a `MERGE_HEAD` refused ahead of every escape and permit, naming `git merge --abort` then `make archive-split F=<feature>` |
| `src/guards/builder_confine_hooks/sleep.rs` | `builder_confine_hooks/sleep.rs` (477 T413): a builder's Bash call that only sleeps (`sleep <n>`, `tail -f /dev/null`, `tail --pid=$$`, bare or under `timeout`) while its plan review is unanswered (`builder_stop_hooks::review_in_flight`) refused naming `make wait-reply FORM=plan-review` and the launch's output file; a `tail --pid=<n>` on a process passes; `REVIEW_SLEEP_OK` escapes |
