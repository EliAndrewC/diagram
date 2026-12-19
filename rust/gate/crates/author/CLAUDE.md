# `rust/gate/crates/author/` - the `author` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `author` | the authoring tools (T135, `ask:449-phase3-remainder`): `l7r-gate claim` (`claim.rs`, `make claim` and `create-new-feature.sh`; its lock and mirror `core`'s `record::repo`, shared with `make download-add`), `trial-start` and `trial-review` (`trial.rs`, the trial claiming in process), `patch` (`patch.rs`, the anchored-edit sweep); | core |
|  | `speckit feature-dir` and `speckit presets` (`features.rs`, `.specify/scripts/bash/common.sh`'s inline Python, T143) |  |
|  | `tooling-home` (`tooling_home.rs`, `make tooling-home`, 496 T17): the mirror's ledgers, locks, archive and caches moved from `.specify/` to `.tooling/`, each by one exchange leaving a link; the paths themselves are `l7r_base::tooling_home`'s |  |
