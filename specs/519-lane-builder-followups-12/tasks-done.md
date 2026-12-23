# 519-lane-builder-followups-12 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T06 [kind: structural/tooling] once 516 T03 and 516 T19 are both on staging, delete the code of l7r-gate rust test --dependents, which make builder-checks no longer asks (516 T03): tested in rust/gate/crates/rustc/src/rustc/dependents.rs, reached in kept/reach.rs, its joined test builds in kept/joined.rs, its arm in reaching.rs and only.rs, and their tests; keep what test --reaching and the promotion's joined builds use
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T07 [kind: local/tooling] the push checks' record build holds no place: the push row `record` (rust/gate/crates/cohort/src/push.rs, record_check) builds the record's site inside the hand-in's or landing's own process, 427 MB as `record check record` measured alone on 2026-12-23 (/usr/bin/time, tree b5), and hand-ins peaked at 339 to 392 MB in the memory sampler's log; several hand-ins at once are outside 511 T93's places. Take a place around that row, a landing's wait ended at 15 minutes
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
