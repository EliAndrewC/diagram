# 519-lane-builder-followups-12 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T06 [kind: structural/tooling] once 516 T03 and 516 T19 are both on staging, delete the code of l7r-gate rust test --dependents, which make builder-checks no longer asks (516 T03): tested in rust/gate/crates/rustc/src/rustc/dependents.rs, reached in kept/reach.rs, its joined test builds in kept/joined.rs, its arm in reaching.rs and only.rs, and their tests; keep what test --reaching and the promotion's joined builds use
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
