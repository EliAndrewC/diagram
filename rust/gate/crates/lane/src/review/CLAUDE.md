# `rust/gate/crates/lane/src/review/` - the tier review's carry

The `lane` crate's rows for `review.rs` and `review/`, split out of `rust/gate/crates/lane/CLAUDE.md` (484 T62) when that file
reached its `docs/settings/md-size-baseline.jsonl` row; the crate's other rows stay there. A path a row names bare is under the
crate's `src/`.

One entry a line (468 T03): add an entry as its own row, never inside another's.

| | look here when | |
|---|---|---|
|  | `review/own.rs` (468 T117): the fix-up check's carry commits the task lines it filed alone on the tree's HEAD (`git merge-file` of its own change onto HEAD's text, another writer's edit left), and names a finding a task line already carries (`task`'s `task_add/carried.rs`) in place of filing it |  |
|  | `review/own.rs`'s `Wrote` (477 T132): the carry commits only the exact text each filing names (`task`'s `task_add::cli_wrote`) - the file now less that text laid onto HEAD as the base - so another writer's edit made while it filed (lane-281's d2eb2b8d64 swept a spec-cycle's) stays in the tree; a text no longer in its file, or a file outside the tree, commits nothing and says so |  |
|  | `review.rs`'s carry (468 T152): a carried finding `task_add/trivial.rs` reads as trivial FOLDED, no task (`reviews`' `tier_review/fold.rs`), and the next fix-up the runner starts handed it under `Mend:` (`dispatch/builder.rs`'s `mend`), once |  |
|  | `review/carry.rs` (477 T06, split out of `review.rs` at the 1,000-line bar): a tier review's carried findings filed as tasks - `fixed`'s and `record`'s filing, `home` (a fix-up's own finding filed under the answered findings' one feature, each read through `review/follow_ups.rs`'s `filed_into` first, so a 468 and 470 mix is 477, else `HOME`), the deferral and `own`'s commit |  |
|  | `review/own.rs`'s `commit` (477 T211): the carry's commit waits on the tree's commit lock (`reviews`' `clone_lock`) before it reads HEAD, so it never lands on a merge a `make file-staged` has the clone at |  |
|  | `review/own.rs`'s `Wrote::moved` (484 T62, lane-345's f417): each record a filing's archive step changed laid onto HEAD's text first (before -> after), a record it removed taken out of the commit, the filing's own texts then - the moves no longer left uncommitted in the coordinator's tree |  |
|  | `review/carry.rs`'s `Refused` (484 T64, lane-348's f418): a refused filing gives back its archive step's moves too, committed as a kept filing's are - alone where nothing was filed, `filed as none` in the subject |  |
|  | `review/carry.rs`'s `kinded` (477 T343, its plan review): a carried finding is filed with a kind tag, `l7r_gate_core::change_kind::carried`'s - a local fix in the domain of the first change it names whose line is tagged, else `local/tooling` - so it counts under a kind once it lands; a title already tagged kept |  |
|  | `snapshot/review.rs` (483 T55, the correctness tier's ask): at `review-tier` `staged-to-develop` the correctness tier owes each snapshot's tier review at its `snapshot` line (bundle, one `owed` line moved to `tier-cycle`), holds green checks (`review-held`) until it is green, ejects the changes a red one's findings name or files one repair (`review-released`), and moves no `develop` at a green bisection prefix; `plan`'s `tier_review_owed_for` refuses a push over a move whose review is not green |  |
|  | `review/at_once.rs` (477 T542): `l7r-gate task-add` (the binary's `task_verb` routes it here): a filing kept in the coordinator's tree at `staged` (`task`'s `task_add::coordinator::at_staged`) commits what it wrote alone on HEAD by `own::commit` - its box, its plan stub, its archive moves, another writer's draft of the same files left uncommitted - and files that HEAD by `land --file-staged` with `COMMITTED=1`, so the box and its stub reach `staging` together; a commit that does not lay, or a door that refuses, said with the command that does it; its tests `review/at_once/tests.rs` |  |
