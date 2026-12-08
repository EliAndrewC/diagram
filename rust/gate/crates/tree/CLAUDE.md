# `rust/gate/crates/tree/` - the `tree` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `tree` | `stamp` (the green-gate stamps, T063), `delta` (the delta, `is_engine`, the engine key), `state` (`.git/verification-state.json`, T72; its tooling hash and `hashing`'s `config-hash`, the pytest phase's keys, left with pytest, T213), `exempt` (`docs/settings/coverage-exempt.json`), `lock` (`lock`, `own-make`, T067), `measure::ratchet` (`docs/settings/ratchets.json`), `checks::needs` (which retained check a change starts), `top()` | core |
