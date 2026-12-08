# Tasks - feature 484, docs/ and dev/ cleanup: an inventory first, then one documentation home, an index, and files kept small

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07 and 2026-12-08); `spec.md` (FAITHFUL, 2026-12-08 round 2, 4a7662eb98); `plan.md`, its decisions D1 to D7.

**The order** (spec FR-001, SC-007; plan D4, D6): T01, the inventory, is a measurement; its one-page table is the record of what was done and why, handed to the GM with the result, not a gate (no pool hold, no GM question). T02 builds the size check without arming it and may run any time before T08. Each task waits only on the tasks it depends on: T03 after T01; T04 and T05 after T03; T06 after T05; T07 after T06; T08 last, after T02, T04 and T07. The table may split T03, and T05, into one task per folder group, filed then with `make task-add`; a split task takes its parent's waits, and each task waiting on the parent waits on it too.

**Each task's kind and its queue line** (`make queue-add F=484 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=measurement MEASURES=1`; T02 `KIND=fix CRATE="rust/gate/crates/checks"`; T03 `KIND=fix WAITS="T01"`; T04 `KIND=fix WAITS="T03"`; T05 `KIND=fix WAITS="T03"`; T06 `KIND=fix WAITS="T05"`; T07 `KIND=fix WAITS="T06"`; T08 `KIND=fix CRATE="rust/gate/crates/checks" WAITS="T02 T04 T07"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (measurement) the inventory: metadata for every docs/ and dev/ path, capped peeks, the one-page table for the GM, under the 2,500,000-token budget and the 25% soft cap (plan D1-D3)
      research: rendering
- [ ] T02 (fix) the size check built, not armed: l7r-gate check md-size in the checks crate - the 20,000-byte bar, the baseline ratchet, the roll-over list - run by hand and in its tests (plan D5)
      research: rendering
- [ ] T03 (fix) the table's moves, merges and deletes, no GM yes waited for: one docs/ tree nested by kind, every reference changed in the same change, each tool run on the new layout, moved.md for 483 (plan D3, D6)
      research: rendering
- [ ] T04 (fix) roll-over: dev/review-ledger.md split by month within the bar, every appended .md in docs/ and dev/ rolling over, roll-over tasks filed for the rest (plan D5, D7)
      research: rendering
- [ ] T05 (fix) the oversized .md left in the docs/ tree split within the bar, docs/process-decisions.md among them (plan D3)
      research: rendering
- [ ] T06 (fix) the GM's words: quotes in the docs/ tree replaced by pointers to request.md or docs/gm-rulings.md (spec FR-010)
      research: rendering
- [ ] T07 (fix) the indexes: the root CLAUDE.md's folder list, a CLAUDE.md in docs/ and each kind folder, each within 2,000 bytes (spec US3)
      research: rendering
- [ ] T08 (fix) the size bar armed: the baseline recorded, check md-size in make quick and make static (plan D5)
      research: rendering
- [ ] T09 a measure subcommand for a pass's spent tokens: fold an agent transcript by message id (input + cache creation + cache read + output), as dev/measurements/2026-12-08/484-t01-inventory/spent.sh does in jq; 484 T01 read it 6 times, 1,525,629 tokens over 21 calls, and every budgeted pass needs it (rust/gate/crates/measure/)
      research: rendering
- [ ] T10 T03 split (a), first: dev/process, dev/audits, docs/process-decisions.md and docs/process-idents.md to docs/process/, and the 5 measurement units an ident folder cites into it (dev/measurements/2026-12-08/484-t01-inventory/measurements-units.tsv; FR-008, 483 starts here)
      research: rendering
- [ ] T11 T03 split (b), after (a): dev/measurements' other 144 units, session-records, work-budget/, review-ledger.md, the .jsonl logs, guard-messages.tsv, phase-*-close.md, timings.md, history-rewrite-301.md to docs/records/ (table.md rows)
      research: rendering
- [ ] T12 T03 split (c), after (b): dev/rust-gate (cohort.rs RUST_LOG) and dev/idle-log (idle_tests_hooks.rs, rustc/kept.rs) to the l7r-records store as 462 T595 did; dev/placement-stages and the .gitignore lines 100 and 142 deleted; docs/session-clones.md deleted after its 3 code references repoint (table.md)
      research: rendering
- [ ] T13 T03 split (d), after (c): the guidance .md of docs/ and dev/ to docs/guidance/{process,engine,maps,research}/, docs/guards/ with them, tool inputs to docs/settings/, rebuilt artifacts to docs/generated/; dev/ left empty (table.md rows)
      research: rendering
- [ ] T14 the tier review of batch lane-307: finding f376 (edge, on 9639e01705, 484 T01; carried, not fixed in place, 468 T165) - table.md marks docs/migration-plan.md DOUBTFUL ("its status table is Python-era ... kept for the GM"). But it sits in a `move` row to docs/guidance/maps/, and T13's line moves "the guidance .md of docs/". The spec's Edge Cases say a doubtful path is "not guessed into an action; it stays where it is, for the GM to rule on". Fix: give docs/migration-plan.md its own `keep` row in place, marked doubtful with its evidence, and leave it out of T13's move.
      research: rendering
- [ ] T15 the tier review of batch lane-307: finding f377 (edge, on 983b761924, 484 T02; carried, not fixed in place, 468 T165) - In `md_size::cli`, `--base <rev>` resolves the rev with `git_text(rev-parse)`, which returns "" when git fails. So an unresolvable `--base` silently falls back to `touched(root, "HEAD")`, and `raised()` skips the ratchet. A committed .md grown past the bar, or a raised baseline row, then passes with exit 0 instead of being refused. Fix: when the rev given to `--base` does not resolve, return `Outcome::usage` (code 2) naming the bad rev, and add a test for it. The default base, used when no `--base` is given, does the same as question_size and is not part of this finding.
      research: rendering
- [ ] T16 the tier review of batch lane-307: finding f375 (scope, left open by the fix-up df2f07894b, stops: no; carried, 464 T124) - The commit files T09 in 484's tasks.md and adds a stub section for it to plan.md. T09 is a new `measure` subcommand in rust/gate/crates/measure/ that folds an agent transcript into spent tokens. The spec's Scope puts every folder outside docs/ and dev/ out of 484, except for references to moved paths and the size check's code. Neither the GM's request nor the task line asks for a token-fold tool, and the plan says T01's script is "a measurement, kept with its results, not shipped". The `task/484-T09` branch has no commits past 9639e01705 and T09 is not in queue.txt, so the only thing to undo is the filing. Fix: remove the T09 line and its stub section from 484's tasks.md and plan.md. If the tool is wanted, file it in a tooling feature instead.; the check: The fix-up does what the finding said to do: T09's line is gone from 484's tasks.md, its stub sections are gone from plan.md, nothing else in specs/484-docs-dev-cleanup/ still names T09, and the commit merges cleanly onto staging. But the finding's premise is now out of date, so the scope problem it raised is only half fixed. It said task/484-T09 "has no commits past 9639e01705", so removing the filing would undo everything. That no longer holds. c9cec661a6 ("484 T09: l7r-gate measure spent and make spent TRANSCRIPT=", 00:56, before this fix-up at 01:00) is on that branch and already in staging (2cc801a3be). It adds the `make spent` target in the Makefile, a row in docs/make-targets.html, rust/gate/crates/measure/src/measure/spent.rs with its tests, and the dispatch in measure.rs. Once df2f07894b lands, staging will hold the out-of-scope token-fold tool with no task filed for it, and it will reach main as 484 work. The finding called that work outside 484's spec, and the plan says T01's script is "not shipped". To finish: revert c9cec661a6 out of staging, or, if the tool is wanted, file it in a tooling feature that the GM has approved, whose task owns that commit. Either way, the unfiling should not land on its own and leave the code behind.
      research: rendering
- [ ] T17 question-size's --base falls back silently as md-size's did before 484 T15: rust/gate/crates/checks/src/checks/question_size.rs:190-197 resolves the rev with git rev-parse, an unresolvable one yields an empty string, so the check quietly runs on the touched files - refuse it with exit 2 naming the rev
      research: rendering
