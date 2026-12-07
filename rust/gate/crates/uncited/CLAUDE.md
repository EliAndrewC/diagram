# `rust/gate/crates/uncited/` - the `uncited` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `uncited` | `record uncited <command>` (`make uncited DO=...`, `make cite-uncited`): `scripts/record/uncited.py` and `uncited_imports.py` ported (T147, phase 4's S3b, `ask:449-phase4-slices`) - the set `set.rs`, the rule `rule.rs`, the fetch's lanes `fetch.rs`, the filter's bundles and verdicts `bundles.rs`, the duplicates `dupes.rs`, the entries `entries.rs`, the imported copies `imports.rs`, Python's `random.sample` `random.rs`, the command line `cli.rs`; the one writer of the filter's lists (`research/not-kept.jsonl`, feature 312's kept list and import check, `lists.rs`); | core, research, archive, downloads |
|  | `install`'s reservation is `record`'s, handed in |  |
