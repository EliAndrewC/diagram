# Tasks - feature 496, retire Spec Kit

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-19 round 2, 6103f1b6bc); `plan.md`, its decisions D1 to D10.

T02 to T24 are written out in `plan/d10-task-list.md`; the session files them from it by `make task-add`, in its order.

## Tasks
- [ ] T24 [kind: docs/tooling] (waits: T01-T23 land) the closing searches over the whole tree, after T25, after T26, after T28, after T29 (plan D9; spec SC-003, SC-005, SC-007, SC-008): SC-003's with FR-005's exceptions alone, each run and its result recorded, each hit named as one of the spec's exceptions or fixed here; nothing is renamed or reworded for holding the word "specify", the SPECIFY_* settings included (the GM 2026-12-18, request.md) Also (496 T12): rust/gate/crates/ci/src/ci/features.rs still says 'no spec-kit feature is named' in a message, its test holding the words; RULE_WAS in rust/gate/crates/plan/src/plan/template.rs is kept on purpose.
      research: rendering
- [ ] T26 [kind: mechanism/tooling] nothing refuses a research footnote of no allowed form: make footnote-census counts 64 such notes of the record and says 'the gate will name them' (run 2026-12-18), and footnote_form in rust/gate/crates/research/src/citations.rs has no other caller since tests/interactive/test_footnotes.py went with pytest; nor was a Rust check found for a registry entry with no URL, an unmarked foreign quotation or a note settled without two dated passes; research-doctrine/part-2.md and part-3.md still name the deleted tests as what holds them
      research: rendering
      folded in: [kind: mechanism/tooling] six more record rules nothing refuses since their Python tests went with pytest (docs/guidance/research/research-doctrine/part-2.md and part-3.md, rows 16, 17, 45, 46 and 57, searched 2026-12-19): a bare or mis-targeted source key, a canon entry that does not link its notes on GitHub, a Grounds or Evidence field left visible, a glossary term nothing uses, an intro paragraph's shape, a Sources roster; each gets a Rust check where the record's build runs (rust/gate/crates/research/src/record/site.rs) or its row says why an agent alone holds it
- [ ] T29 [kind: local/tooling] (waits: T21-T22 land) the messages that name Spec Kit drop the name: T23 takes comments and changes no code line, T22 the commands and the log category, so no task takes the strings - rust/gate/crates/ci/src/ci/features.rs:24 ('no spec-kit feature is named', pinned by features/tests.rs:11), rust/guard/src/guards/no_branch_hooks.rs:60 ('Spec-kit: export SPECIFY_FEATURE'), rust/guard/src/guards/clone_sync_hooks.rs:577-579 (three uses, and 'when spec-kit resolves FEATURE_DIR', false once T16 lands); found by T15, 2026-12-18; each changed guard message through make guard-messages
      research: rendering
- [ ] T36 [kind: local/tooling] make archive-split keeps an index entry whose part no longer holds the task: fold and place (rust/guard/shared/records/src/features/archive.rs) only add to archive/index.json, so after 496 T31's stub was cut from archive/plan-done/012-T11-T31.md on 2026-12-19 it wrote 0 parts and T31 stayed listed there, corrected by hand in repair r639. The verb drops a task from a part that holds no section of it, and refreshes INDEX.md's bytes
      research: rendering
- [ ] T37 [kind: local/tooling] the guards still hold tests/rolls.py, deleted with the Python engine: its Read notice and edit refusal in rust/guard/run_state/src/guards/guard_file_hooks.rs, its rows in make_only_hooks.rs and rust/guard/shared/base/src/guard_files.rs, and the cases for it in tests/hooks/test-guard-file-hooks.sh section 6 and test-make-only-hooks.sh, all judging a file no tree has; remove them, or name what holds the rule of docs/guidance/engine/test-cost.md now (found by T12)
      research: rendering
- [ ] T40 [kind: local/tooling] rust/gate/crates/lane/src/lib.rs:20 imports check_lock, which only that crate's tests use since 497 T86 (f28bbfd643): the tool build warns unused_imports (1 warning); import it under cfg(test)
      research: rendering
- [ ] T41 [kind: local/tooling] rust/gate/crates/rustc/src/rustc/tests/ninth.rs:43 (497 T96) red once in 496 T20 r667's builder-checks run of 2026-12-20T14:28Z (eight(): 7 tokens taken, 8 expected; 446 passed, 1 failed), green run alone (4 of 4): the test's scratch tokens raced by a sibling test under load, kept in /diagram/.git/l7r-events/rust-failed/1797776874-rust-gate-crates-rustc-1037453.txt
      research: rendering
