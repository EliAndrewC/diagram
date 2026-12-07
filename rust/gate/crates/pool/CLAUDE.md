# `rust/gate/crates/pool/` - the `pool` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `pool` | the pool walk and the pool index (T220, phase `pipeline`, rebuilt from `specs/449-rust-codebase/derivations/T219-pipeline.md`): `walk.rs` (each pool directory listed once, each map folder classified once - hamlet, generated compound, hand sheet, frozen exhibit, or reported - its entry names kept for `Map::has`), `index.rs` (`pool/index.html`, every map of both trees, written only when it differs), `counts.rs` (the derivation's counted kinds behind `counters`); and (T221) the generation cache, `cache.rs` (the read table `cache/table.rs`, the entries `cache/entry.rs`, the engines' build ids `cache/engine.rs`, the font set `cache/fonts.rs`, the hold `cache/hold.rs`, a map keyed and drawn `cache/draw.rs`) and `make map`'s one driver `map.rs`; | - |
|  | `l7r-gate pool index|find|list|map`, and its own program `l7r-pool` (`counts <tree>`, the work-budget review's counting run, the second of two runs over the whole stage). `reviews owed` asks `l7r_gate_pool::Currency` (`is_current` over many maps, one walk and one launcher start an engine, T231) in process. Every consumer of the pool asks it: `reviews` (owed, prereq, snapshot), `measure` (the work-budget review; `maps-moved`, a map's drawing beside the mirror's, T230), `trials` (the model trial), `arbiter`, `bundle` (the depiction's page), `review-gate.sh`, and `rust/mode_a` (the pool sweep, the census, the map match). It names no other crate, so the gate and the Mode A engine both build on it |  |
