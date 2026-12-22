# `rust/gate/crates/pages/` - the `pages` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `pages` | the page sessions' tools (T137, `ask:449-phase3-remainder`): `l7r-gate page-session` (`runner.rs`, `make page-session`'s detached runner, which starts itself again as `page-session --work`, the argv the stall watchdog knows; its loop `runner/work.rs`, the watch `runner/watch.rs`, the retry `runner/retry.rs`), `brief-load` (`brief_load.rs`, the write cap's count, asked in process), `coord` (`coord.rs`, `make lines` and `make append`, the ledger row's lint and cost `reviews`', in process), `research-claims` (`research_claims.rs`, `make research-claim(s)`, the sheet's `flock` the one `flock(1)` takes), the escape taken outside a hook (`escape_log.rs`, `make reserve`'s key cap and the runner's write cap, in process; its command form `escape take` left with `reserve-prefix.py`'s reservation, T145) | core, reviews |
|  | `runner/work.rs`'s `filed` (477 T88): a page-session queue's end runs the gate's `land --file-pages` in its tree before `ALL DONE`, its words one `filed rc=<code>` line of the run log |  |
|  | `runner/work.rs`'s `work` (477 T154): the queue marked running (`core`'s `page_queue::hold`) from its start to its end, finished or raised, and its end's filing told by `L7R_PAGE_QUEUE_END` that it is the queue's own |  |
|  | `trees.rs` (501 T97): a research queue's own tree - `page-session --take <brief>...` prints an idle one of `pages`, `pages2`, `pages3` brought to `staging`'s tip, or makes the next, up to the knob `research-trees`, a resumed session's its old one; `--idle` lists those with no queue, for `make file-pages` | base, lane |
|  | `coord/handoff.rs` (477 T527): `make append` to a feature's `specs/<feature>/briefs/handoff.md` that would take it past the md-size bar first moves its whole earlier `## ` sections (all of them where the line opens the next) into the next numbered `handoff-<n>.md`, a pointer line left where they stood, both staged; `docs/settings/md-rolling.jsonl` declares the series rolling |  |
|  | `runner/work.rs`'s `ruled` (477 T534): a queue's end, before its filing, runs the gate's `record record-owed --ruled-since <its start>`, the units its own arbiter ACCEPTs closed answered, its words one `ruled rc=<code>` line |  |
