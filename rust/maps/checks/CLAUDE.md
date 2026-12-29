# `rust/maps/checks` - the checks of the maps' and the research record's text, and the project's switches

The map project's program `karo-maps-checks`. `karo-gate check <name>` starts it for the names that `.settings/project/checks.toml` lists,
times and records the run, and is not built on it: [`../../gate/crates/checks/src/checks.rs`](../../gate/crates/checks/src/checks.rs).
Develop's refresh builds it and keeps it.

| open (under `src/`) | when |
|---|---|
| `partial_citations.rs` | a footnote refused for citing a source no one can wholly read, with no confirmed passage |
| `question_size.rs`, `question_size/` | a research page past its size cap, a page's own limit, an edit for size that changed a claim |
| `research_pointers.rs`, `research_pointers/` | a pointer to the research refused, at the push or, by `spec-rows`, at a filing of specs; a test to be let name pages of its own |
| `tree_scans.rs` | the rules that a read of the whole tree asks, each a row: `citation_inventory.rs`, `modal_split_pointer.rs`, `research_boxes.rs`, `settlement_review_contract.rs`, and what other crates answer |
| `switches.rs` | `make switches`: `claims`, `port` and `research` of `.settings/switches.toml`; started by the line `switches` of `.settings/project/commands.toml`. Every other knob of that file (`make tiers`) is `rust/guard/shared/lane/src/tiers.rs` |
| `map_work.rs` | whether the map work is on hold (`make tiers`' `map-work`), and the line a skipped step prints |

`entry-headings` is the `registry` crate's `headings.rs`, `claims-rekey` the `claims` crate's.

A new check: its module, its arm in `lib.rs`, its line in `.settings/project/checks.toml`, its row in
`rust/gate/crates/checks/tool-registry.json`, and its caller. It judges the tree it is started in, or the one its words name.
