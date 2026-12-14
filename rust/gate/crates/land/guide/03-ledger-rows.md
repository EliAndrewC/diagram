Load this file when: working on who writes the review ledger's rows for a task - the hand-in's write (`hand_in/rows.rs`), the
landing's filing onto `staging` (`rows_filed.rs`) or the filing's write (`file_staged/plan_rows.rs`).

# `rust/gate/crates/land/` - the ledger rows' writers

These rows of the `land` crate's table are a part of their own (486 T09), the index `CLAUDE.md` standing at make quick's md-size
bar; [`../CLAUDE.md`](../CLAUDE.md) is the index and lists this part. A path a row names bare is under the crate's `src/` unless it
says otherwise; one entry a line, as there.

| crate | look here when | builds on |
|---|---|---|
|  | `hand_in/rows.rs` (486 T09, plan D7): a hand-in writes its tasks' plan-review rows and the rows of the passes traced to its feature (`ledger-owed --write-plan-reviews` and `--write specs/<f>/`, both `--landing --tasks`, in process) into its tree before its first pass, so they ride in its one commit, and where both writes ran its commit's message takes the trailer `MARK` (`Ledger-rows: written by the hand-in (486 T09)`, `stamped`); a write that fails is said, never refused, and leaves no mark; its tests `hand_in/rows/tests.rs` and the lane's flow cases 3 and 5 |  |
|  | `rows_filed.rs` (486 T09, plan D7): the landing writes no ledger row (`cheap.rs`'s `write_ledger` gone); the cutoff: a landing task whose newest hand-in in the pool's log names a commit whose message lacks the hand-in's `MARK` was handed in before T09 (or by a binary built before it), and for those tasks alone, where the check would refuse, the two writes of old (`--write-plan-reviews`, `--write specs/<f>/`, both `--landing --tasks`) run in a scratch tree at `staging`'s tip, only the rows naming the feature and such a task kept, the commit put under `staging` by the filing's own steps 3 and 4 (`file_staged::file_rows`, its one `TAKE_TRIES`), which `reviews`' `ledger_passes/on_staging.rs` reads beside the landing's own ledger; every other owed row refused; no `staging` or a hand-in's first pass files nothing |  |
|  | `file_staged/plan_rows.rs` (486 T09, plan D7): `make file-staged` writes the recorded plan reviews' rows no hand-in owns (`--write-plan-reviews`, the push's form) into the clone before its commit, the write `scripts/sync-with-main.sh`'s push made until 486 T09; its `file_rows` is the landing's door into the filing's steps 3 and 4 (`rows_filed.rs`) |  |
