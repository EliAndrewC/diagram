<!-- Part 1 of specs/486-one-writer-one-home/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D1 - the flow test: its home, and how a red case lands first (US3, FR-009).** The test is the `lane` crate's, under
`rust/gate/crates/lane/src/flow/tests/` (the crate that already depends on `land` and `task`), run by `make rust-test
CRATE=rust/gate/crates/lane` and so by `make done`'s Rust tier (US3 scenario 6, the plan's choice of target). The hand-in, the
ejection and the landing are reached through the land crate's public doors - `l7r_gate_land::land::cli` with the arguments
`make builder-done` and the lane pass it (its `hand_in` module is private), `land::eject_revert`, `land::branches` - and the
promotion through the lane crate's own; T01 reads which door each step has before it writes a case. Every git step is real, on a
scratch repository with a bare origin, as `land/src/land/branches/tests.rs` makes one; the gate's long runs (`make done`, the
cohort, the claims round) are the only stubs, each by the seam the crates' own tests use. A case red on today's code lands marked
`#[ignore = "red until 486 T<n>: <the defect>"]`, its red run recorded in its task's plan section (`cargo test -- --ignored`,
dated); the task that fixes it deletes that line, so its own hand-in runs the case green. No test in the repository carries
`#[ignore]` today (measured 2026-12-13 (`git grep -n '#\[ignore' -- '*.rs'`): two hits, both inside test strings), so T01 runs `make builder-checks` over one ignored
case first; where any check refuses it, each red case lands instead as an assertion of today's defect, which its fix task inverts.
The case that cannot be red today (the eject, if 477 T354's untick already reverts a later tick in the revert commit) lands green
and pinned, said so. T17 refuses to close with an `#[ignore` left in the flow test.

A later change to the lane, hand-in, filing, promotion, landing, ejection or tick extends the test: one line in
`scripts/container/builder/common.md` asks it and the lane crate's CLAUDE.md names the test (US3 scenario 7, the plan's choice: a
rule line, not a check on the diff - the simpler route). This phase's own fixes that change those steps and have no case among
US3's five add one: T03 (`make tick`'s filing onto `staging`) and T11 (a fix's row riding its hand-in). T04 (the queue's read)
and T12 (the runner's restart) move no branch and change none of those steps; their SC-006 and SC-007 tests stand in their own
modules.

**D2 - the tick inside the hand-in (US1 scenarios 1, 2; FR-001, FR-002).** In `land --hand-in`, after step 4's apply verifies and
before the one commit, the tree (base plus work) is ticked by `l7r_gate_task::tick::tick` for the hand-in's own task and each task
its message builds inside it (`Built here:`, `ALSO=`), every check that tick runs at promotion today run here; the landed check
alone is left out, as `--landing` leaves it today. Its writes - box, verify note, archive move - are staged into the hand-in's
commit. A refusal puts the tree back as step 4's refusal does (the work uncommitted, the scratch ref gone, nothing on `staging`)
and prints the tick's words. The feature report a closing tick asks is written then, by `make feature-report WRITE=1`'s writer,
into the same commit (the plan's choice, T15: `land/src/land/closing_report.rs`'s lane-side writer then goes). Two hand-ins
ticking one `tasks.md` meet at the carry's rules as two edits of one file do today (edge case 1); T05 adds that case to its tests.

**D3 - who stops ticking (US1 scenario 3, FR-003).** All three routes that tick on main are REMOVED, none filed onto `staging`:
with D2, a hand-in's commit holds its tick, so main holds the tick wherever it holds the work. The direct route (`direct.rs`'s
`tick_held`, 461 T233) pushes `develop`'s tip or a pick of the blocking change, each carrying its tick; the other route
(`other_route.rs`, 461 T235) and the owed tick (`owed_tick.rs`, 477 T24) meet only hand-ins made before D2 lands, which T13 ticks
by `make tick` (edge case 3). The promotion's ticks (`promoted.rs`, its `promoted` line's `ticked` and its `owed` tick line) go;
`make land`'s ticks (`ticks.rs`), the first pass's tick checks under `L7R_LANE_BATCH` (the hold that kept 26 of 477's hand-ins on
2026-12-13, spec Input) and `snapshot_box.rs`'s owed note go with them. `already_built.rs` already files its withdrawal tick onto
`staging` and is kept.

**D4 - the ejection reverts the tick inside the ejected commit (US1 scenario 4, FR-004).** `eject_revert/untick.rs` (477 T354)
unticks a task whose tick is a commit AFTER the ejected change; it is widened to a tick INSIDE the ejected commit, by the same
reopening (`reopen`, `archive::take_out`, the plan section back), so box, archive move and the hand-in's own `arbiter.jsonl` row
(D8) are reverted in the one revert commit. `kept` still keeps every other record path as the tip has it.

**D5 - `make tick` files onto `staging` (US1 scenario 5, FR-005, SC-010; T03's flow case).** In the clone, `make tick` commits its tick and archive move
and files that commit by the filing's own code (`file_staged`'s by-ref filing), never pushing main or moving `develop`; in a pool
tree it is refused, naming the hand-in (the plan's choice: a builder's tick is its hand-in's, D2).

**D6 - `waits=` reads `develop` (US1 scenario 6, FR-006).** `builder_queue/facts.rs` reads whether a WAITED-ON task is done from
its box in `develop`'s tasks and archive, not `staging`'s. Only that read moves: the open-task list the queue offers and the
filings it reads stay at `staging`, so a task handed in (its box ticked on `staging`) is not offered again. It lands BEFORE D2
(D11): once a box ticks at hand-in on `staging`, a wait read at `staging` would be met before the correctness tier passed the work.

**D7 - the landing's records (US2 scenarios 1-4, FR-008; T09, T10).** A task's plan-review ledger rows and the passes traced to it
(`cheap.rs`'s `write_ledger`, two `ledger-owed` writes) are written by its hand-in into its commit (US2 scenario 1); the landing's
first pass checks them and writes none. A row owed at landing for a hand-in made before this phase is filed onto `staging`.
The plan reviews' rows the push writes and commits today (`scripts/sync-with-main.sh`'s `push_cmd`, `ledger-owed
--write-plan-reviews`, 385 T72) are written instead where the review's task is handed in or filed: a builder's by its hand-in,
the session's own plan reviews by `make file-staged` into its filing commit; the push writes none (T09).

The landing's other records follow one rule, the plan's choice: a generated file a check compares is regenerated by the hand-in or
filing that moves its input; one no check compares is regenerated where the landing regenerates it today and that commit is filed
onto `staging`, reaching main with the next batch. By that rule (read 2026-12-13 in each file's reader):

- the make-targets page - compared by the push's `make-docs` check (405 T46): at the hand-in that moves the Makefile;
- the claims index and deferred list - their keys read by the claims gate to say which claims a change owes (`claims/index.rs`),
  so a moved unit's rows (`claims rekey`) are re-keyed by the hand-in that moves the unit;
- each touched ident's `refs.json` - its `names` list compared by `check process-idents` (`process_idents/refs.rs`; `named_by`,
  `citations` and `rules` unchecked, 483 T12): at the hand-in or filing whose change touches the ident, as the filing already
  does (`process_refs::filed`), for those idents alone. `refs.json` is tracked state, so it rides in the hand-in: his later words
  supersede his answer of 2026-12-12 to 483 T09 ("regenerate at landing", only the idents the batch changed) - "that seems like
  it should apply to **all** of the state" (his words, 2026-12-13) - and the proposal he approved (477#5) says "promotion and
  landing write nothing of their own". The session's ruling of 2026-12-13, not a question for the GM: his "only do it for
  decisions naming files changed in the batch" (2026-12-12) is kept, and T10 waits on nothing of his;
- what the gate regenerates under `pool/` (`long_runs.rs`'s `commit_regenerated`) - no check compares it before the next gate
  regenerates it: regenerated at landing, its commit filed onto `staging`.

`land-tooling.sh` is work by another route (US2 scenario 4): its ledger rows ride in its one tooling commit, as a hand-in's do.
Session and tool writes outside a hand-in (`make gm-review`'s family, the spec cycle's `ledger-owed --commit`, the carry's
filings, arbiter rulings) reach `staging` by `make file-staged` (`hand-in-base` `staged` since 2026-11-29,
`docs/settings/switches.json`); none of their own commands pushes main or moves `develop` (observed 2026-12-13, method: D12's
search and a read of `sync-with-main.sh`'s `push_cmd`, whose plan-review rows move as above), so US2 scenario 2 asks no change
beyond that one, and T17 re-runs the search.

**D8 - a fix's state in its tracked row (US2 scenario 5, FR-011).** Rows keep `arbiter.jsonl`'s form: done is today's `{"fix_of",
"status": "done", "note", "test", "utc"}` plus `"task": "<feature> <task>"`, written by the fix's own hand-in into its commit;
pending is `{"fix_of", "status": "pending", "task", "utc"}`, written by the commit that pends it (`make builder-done ...
ARBITER_FIX=`'s hand-in; `make arbiter-fix-done ... LANDING=` in the clone, filed onto `staging`). The pending entry in the clone's
git directory (`pend_fix`) is retired, the plan's choice: its readers read the rows at the branch they judge, so a fix is done
where its hand-in is and open where it is not. `closing/landing.rs` settles nothing at landing. D4's untick takes out the ejected
hand-in's own row, done or pending, as it takes out a later tick's done rows today. T11 builds the writers (the rows and the
retired entry); T16 the readers, the landing's settling gone, the untick's row and SC-009's test.

