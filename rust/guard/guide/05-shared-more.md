# `rust/guard/` - the `l7r_shared` crate, continued

These are further rows of the guard crate's file table for the `l7r_shared` crate (`shared/`): [`02-shared.md`](02-shared.md)
reached the 20,000-byte bar, so new rows go here (485 T02). The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this
part. A path a row names bare is under `rust/guard/`, not under this `guide/` folder.

| file | look here when |
|---|---|
| `shared/src/procedure.rs` | a task's procedure (485 T02, plan D1, D2): the tag `[procedure: <name>]` read (`of`) and placed after a line's leading tags (`tagged`, over `change_kind::placed`); a name's file under `docs/process/procedures/` read into its three parts and `replaces:` line (`find`, `parse`; `None` for US3's `LISTED` names with no file, which run the default); every file checked (`check`, `l7r-gate check procedures` in `make quick`); `builder_queue`'s `procedure=` field carries it onto an entry |
