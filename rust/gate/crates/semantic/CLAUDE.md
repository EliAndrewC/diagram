# `rust/gate/crates/semantic/` - the `semantic` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `semantic` | `record semantic build|find` (`make semantic-index`, `make semantic-find`) and `record search` (`make research-search`): `semantic_index.py` and `research_search.py` ported and deleted (T138, phase 4's S4, `ask:449-phase4-slices` Q11) - a shard's `.npz` read and written as numpy did `npz.rs`, a page read and cut as the index cut it `text.rs`, the corpus in the Python's order `corpus.rs`, the build, `find` and the commit `index.rs`, similarity and its order `rank.rs` (ties in the index's order, the round arbiter's `ask:449-T138-ties`), the combined search `search.rs` with its measures `search/measure.rs`, the command lines `cli.rs`; the embedder is `l7r-embed serve` run as a program (`embed.rs`, through `scripts/gates/l7r-gate.sh embed`), never a dependency | core, research, archive |
|  | `embed.rs`'s `places` (501 T97): the knob `embed-places` (`l7r_lane::tiers::embed_places_at`) handed to the embedder as `L7R_EMBED_PLACES`, how many searches hold the model at once on the machine | lane |
