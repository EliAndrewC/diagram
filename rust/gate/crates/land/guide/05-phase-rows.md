Load this file when: working on the `land` crate's `phase` modules (`phase.rs`, `phase/`).

# `rust/gate/crates/land/` - the `phase` rows

These rows of the `land` crate's table were moved out of `CLAUDE.md` by its roll-over at make quick's md-size bar (477 T423);
[`../CLAUDE.md`](../CLAUDE.md) is the index and lists this part. A path a row names bare is under the crate's `src/` unless it
says otherwise; one entry a line, as there.

| crate | look here when | builds on |
|---|---|---|
|  | `phase.rs` (451 T06: a Phase line per step - carry, cheap, gate, cohort, claims, push - and the `end` line with `tasks` and `landed`; a hand-in's own lines, 462 T586, `src` `hand-in`, never `land`: `found`, `fetch`, `apply`, `first-pass`, `commit`, `keep`, `lane-start` (the binary's, around the runner start) and `end`, and inside `first-pass` one `pass:<name>` a check - `history`, `task-rows`, `records`, `coverage-exempt`, `ledger`, `others`, each gate's script, `push-checks` - read with `jq 'select(.src=="hand-in")'` over the clone's `.git/l7r-events/*.jsonl`), `stop.rs` the TERM handler and `make land-stop`, `inproc.rs` the ledger, holding box and claims asked in process; |  |
