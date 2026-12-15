# `rust/gate/crates/bundle/` - the `bundle` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `bundle` | `record check-bundle` (`check.rs`, `parts.rs`, `keys.rs`, `owed.rs`), `record modal-bundle` (`modal.rs`, `depiction.rs`, its glyph crop `l7r-browser crop` run as a program since T146), the earlier rounds (`earlier.rs`) (T88), the depiction bundle's knobs read in process from the `registry` crate's `conditions` (T149); the round marks (`arbiter/bundle/marks.rs`); | core, owed, research, registry, pool |
|  | `owed-door`, `scripts/owed_door.py`'s door (T87), left with its last caller (T149); |  |
|  | `record::helpers`, the four record helpers as commands and in process (`record quote-verbatim`, `record-prepass`, `style-prepass`, `source-pages`, T145) |  |
|  | `record/bundle/check/behind.rs` (477 T550): `check-bundle` refuses, the bundle removed, where a file it copies differs from `refs/heads/develop`'s tip and develop moved it since the tree's merge base with it - take develop first |  |
