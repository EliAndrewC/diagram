# `rust/maps/checks` - the checks of the maps' and the research record's text

The map project's program `l7r-maps-checks`. `l7r-gate check <name>` starts it for the names that `.settings/project/checks.toml` lists,
times and records the run, and is not built on it: [`../../gate/crates/checks/src/checks.rs`](../../gate/crates/checks/src/checks.rs).
Develop's refresh builds it and keeps it.

| open (under `src/`) | when |
|---|---|
| `partial_citations.rs` | a footnote refused for citing a source no one can wholly read, with no confirmed passage |

A new check: its module, its arm in `lib.rs`, its line in `.settings/project/checks.toml`, its row in
`rust/gate/crates/checks/tool-registry.json`, and its caller. It judges the tree it is started in, or the one its words name.
