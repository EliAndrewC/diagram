# T84 and T86: the guide/ parts of five gate crates, row by row

Load this file when: you ask where a row of `rust/gate/crates/{lane_batch,lane_dispatch,lane_snapshot,process_checks,rustc}/guide/` went
(feature 503 T84, 2026-12-22, read at 29260b48ab). The six files are deleted, with their listings in the crates' `CLAUDE.md` files; git
history holds them.

| part | bytes | rows | rows whose account the module's comment lacks |
|---|---|---|---|
| `lane_batch/guide/01-run-rows.md` | 14,273 | 29 | 0 |
| `lane_dispatch/guide/01-dispatch-rows.md` | 18,156 | 32 | 0 |
| `lane_snapshot/guide/01-run-snapshot-rows.md` | 8,261 | 15 | 0 |
| `process_checks/guide/01-process-idents-rows.md` | 13,639 | 26 | 0 |
| `rustc/guide/01-rustc-rows.md` | 13,996 | 33 | 0 |
| `rustc/guide/02-rustc-slot-rows.md` | 7,000 | 13 | 0 |

- Why deleted and not shortened: each row was the account of one change, and each crate's `CLAUDE.md` names its modules with when to open them
  already (T05, T07). A shortened part would have said the same a second time.
- How each row was held: its task id, its backticked words and its figures were searched for in the crate's sources by a script, then the
  comment passage that names the task was read beside the row (of a long passage, the part around the task id).
- The account under another name than the row's task: `run/snapshot_base/`, `run/sets.rs` and their neighbors name 491 T04, T06, T08 and T18,
  not 499 T99, which only moved them; `process_idents/ident.rs`'s `measured_by_runs` names plan D2; `rustc/kept/reach.rs`'s `changed_name`
  states its rule with no task id; `after_verb` (477 T420) is in `lane/src/pool_run.rs`, not `dispatch/run.rs`; which repairs count as awaited
  (497 T31) is in `rust/guard/shared/lane/src/lane_log/promotion.rs`, which `rustc/slot/critical.rs` names.
- What is in no comment, and was let go: the names of a few tests, the paths of the sources as the rows wrote them, some lane numbers and
  timings given as the reason for a change whose comment gives another (lane-324, the 3.0 s to 1.5 s of `process_idents`' one grep).
- The roll-over in `land_filing/src/guides.rs` needs no part or parts table: it makes one when an index is past the bar.
