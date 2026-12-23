# `rust/gate/crates/uncited/` - the sources read and never cited

`record uncited <command>` (`make uncited DO=`, `make cite-uncited`): each page judged once, kept or recorded as not kept.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `cli.rs` | the commands |
| `set.rs`, `rule.rs` | which pages are in question; the verdicts that need no judgment |
| `fetch.rs` | a page with no saved text fetched |
| `bundles.rs` | the `source-filter` agent's bundles and its verdicts |
| `lists.rs` | the one writer of `research/not-kept.jsonl` and the kept list |
| `dupes.rs`, `entries.rs` | kept pages that are one work; their registry entries |
| `imports.rs`, `random.rs` | the imported copies checked; the sample drawn as Python drew it |
