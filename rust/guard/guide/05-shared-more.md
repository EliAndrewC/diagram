# `rust/guard/` - the `l7r_shared` crate, continued

These are further rows of the guard crate's file table for the `l7r_shared` crate (`shared/`): [`02-shared.md`](02-shared.md)
reached the 20,000-byte bar, so new rows go here (485 T02). The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this
part. A path a row names bare is under `rust/guard/`, not under this `guide/` folder.

| file | look here when |
|---|---|
| `shared/src/procedure.rs` | a task's procedure (485 T02, plan D1, D2): the tag `[procedure: <name>]` read (`of`) and placed after a line's leading tags (`tagged`, over `change_kind::placed`); a name's file under `docs/process/procedures/` read into its three parts and `replaces:` line (`find`, `parse`; `None` for US3's `LISTED` names with no file, which run the default); every file checked (`check`, `l7r-gate check procedures` in `make quick`); `builder_queue`'s `procedure=` field carries it onto an entry |
| `shared/src/builder_brief/live.rs` | the session's live builders (477 T489): each agent of its `subagents` directory whose prompt holds a brief's marker and whose transcript moved within `LIVE_SECS` (600 s, the stall bound), with its tree - read by `make builder-status` (`set_down_hooks/idle.rs`'s `status`, a live builder of no task read as in progress named, never "No builder" beside it) and `make builder-brief` (the task crate's `builder_brief/alive.rs`); `prompt`, the agents' one prompt reader (`set_down_hooks/builders.rs` asks it) |
| `shared/src/speckit/archive/backfill_parts.rs` | feature 413's money `backfill.md` rolled over at the md-size bar (487 T08): a third `series::Series`, its units the column-0 `- <stem> | <amount> | <reason>` lines, its parts `backfill/<nn>-<first>-to-<last>.md`; `full` (the record crate's `money.rs` reads it), `write` (413's alone; `make file-staged` runs it, the land crate's `rolled.rs`) |
| `shared/src/speckit/archive/series/parts.rs` | a part past the md-size bar rolled over (477 T521): `Series::roll_parts`, run first by `write_room` (so by the hand-in, `make file-staged`, `make plan-split`, `make task-add`), keeps a listed part's oldest units within `FILL` and moves its newer ones whole into new parts listed right after it, the file read back byte for byte; a part of one unit stands |
