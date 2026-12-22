<!-- plan-archive: T01 to T02 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t03-to-t06.md`
- `plan/02-t08-to-t10.md`
- `plan/03-t16-to-t17.md`
- `plan/04-t18-to-t19.md`
- `plan/05-t33-to-t36.md`
- `plan/06-t38-to-t41.md`
- `plan/07-t42-to-t39.md`
- `plan/08-t43-to-t46.md`
- `plan/09-t47-to-t51.md`
- `plan/10-t52-to-t58.md`
- `plan/12-t62-to-t65.md`
- `plan/13-t73.md`
- `plan/13-t65-to-t68.md`
- `plan/14-t68-to-t76.md`
- `plan/15-t77-to-t79.md`
- `plan/16-t80-to-t82.md`
- `plan/17-t82-to-t83.md`
- `plan/18-t69-to-t75.md`
- `plan/19-t70-to-t74.md`
- `plan/20-t84-to-t86.md`
- `plan/21-t87-to-t88.md`
- `plan/22-t89-to-t92.md`
- `plan/23-t90-to-t93.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T99 to T99 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
<!-- plan-archive: T94 to T94 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->

### T97 repair r693 (the pinned list of the ledger's readers did not name the task's two new readers)

T97's own section is archived (`archive/plan-done/049-T97-T97.md`); its copy the eject left open here is taken out.

- **Cause**: `eject_revert/tests/ledger_readers.rs` (461 T136) pins every source under `rust/` that names the review ledger. T97 made
  `land_filing`'s `replay.rs` and `settled.rs` name `ledger::folder`, and wrote neither into the list.
- **Why it reached the correctness tier**: `make builder-checks` runs a crate's tests that reach the change by a call, and the readers its
  manifest names (`rustc/reaching.rs`). This test finds its files by walking the tree, so no call leads to it, and `land_carry` named no
  readers. So the test ran at the correctness tier alone, there as in check-3124.
- **Built, the case**: both files in `LEDGER_READERS`, each saying what it reads: a part's name, and in `settled.rs` its size; no row, so no
  task's state. The rows of `folder.rs` and `carry/ledger.rs` say the roll-over too.
- **Built, the class**: `readers` in `rust/gate/crates/land_carry/Cargo.toml` names the crate's test modules that read the tree
  (`carry::tests::appended::`, `eject_revert::tests::ledger_readers::`), so the first tier runs them whenever the crate is checked;
  `make rust-test` refuses a third one left unnamed.
- **The other sites**: the gate crates' tests that open the tree by `CARGO_MANIFEST_DIR` were listed by `git grep`, 2026-12-22. No other
  crate that names no readers was found walking `rust/`: `checks` and `process_checks` declare the whole tree and name their readers.
- **Decided: `rust/` is not added to the crate's `reads`.** A declared read is in the crate's coverage key too (`kept.rs`), so every Rust
  change would measure `land_carry` again. What is left: a reader added in a crate `land_carry` is not built from is met only when
  `land_carry` is next checked.
- **Tests**: the pin itself, seen red in check-3579 and run green here; the runner's choice of named readers is held by its own tests
  (`rustc/tests/reaching.rs`). T97's code is unchanged.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T97 Approach (repair r693, checklist part A)

1. **The goal, in the world.** T97's roll-over reaches `develop`, and a builder of `land_carry` meets this pin before it hands in.
2. **The constraints.** No reader takes a ledger row as a task's state (461 plan D21 step 3's rule (v)); the first tier runs what reaches the change (489 T80).
3. **Where each comes from.** O: the red's output, `/diagram/.git/l7r-lane/attempts/check-3579.log`; the selection, read in `rustc/reaching.rs`.
4. **Do they describe the world here?** Yes: the red named the files the list lacked, and no other.
5. **The order.** The list, then the manifest.
6. **The exits.** Green: `make builder-checks` over `land_carry`, `land_filing` and `records`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `no_reader_of_the_review_ledger_takes_a_row_as_a_task_s_state` passes, and the crate's readers are named.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the correctness tier, which ejected T97.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
