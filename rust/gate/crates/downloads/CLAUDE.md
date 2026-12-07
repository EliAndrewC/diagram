# `rust/gate/crates/downloads/` - the `downloads` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `downloads` | `record downloads`, `record access-tags` (T80-T81); `ingest` ends with the archive's inbox, handed in by `record`'s dispatch (`downloads::Inbox`, T147), and the inbox resolves a download-list entry's keys through `access_tags::entry_keys_of` in process (the `entry-keys` door retired, T147) | core |
