# `rust/gate/crates/pages/` - the page sessions' tools

Research pages worked in headless sessions, in order, from a queue of briefs.
Paths are under `src/`.

| file | look here when |
|---|---|
| `runner.rs` | `make page-session`: the command line, and the detached run it starts |
| `runner/work.rs` | the loop over the briefs, and the queue's end: rulings answered, the tree filed |
| `runner/watch.rs`, `retry.rs` | a quiet session resumed; how long a failed one waits |
| `brief_load.rs` | how many questions a brief assigns, which the write cap counts |
| `research_claims.rs`, `research_claims/moving.rs` | `make research-claim`, `make research-claims`: the sign-up sheet, never opened by hand; the sheet moved |
| `escape_log.rs` | an escape taken outside a hook, logged |
| `trees.rs` | a research queue's own tree: `page-session --take` finds or makes one, `--idle` lists those with no queue |

Which tasks a tree has taken is `rust/guard/shared/lane/src/tasks_taken.rs`, which the lane's runner reads too.
