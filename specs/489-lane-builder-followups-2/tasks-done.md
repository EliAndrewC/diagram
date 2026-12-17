# 489-lane-builder-followups-2 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T02 [kind: mechanism/tooling] 489 plan step 1, the cap (D2, D3; US1, FR-001 to FR-003, FR-010, FR-013): make task-add refuses a feature's 100th task counting every task it holds (TASK_CAP, one setting), refuses any task in a Closed feature, and names the feature's **Successors**: or, with none, the GM's two routes; SC-001
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T09 [detection] [blocking] [kind: local/tooling] a correctness-tier repair handed in keyed 'main r<n>' never clears the tier's wait: check-3035's red (rust/gate/crates/rustc tests/pool.rs) filed repair r603 at 15:57Z; its fix c8101e5a3f ('main r603: ...', report l7r-reports/main-r603.md) reached staging, yet the tier's waits line (4190836ae6 on f9f6f87844, repair r603) stood and the runner re-ran the same cut through 7 starts with no snapshot for 3.4 h (2026-12-17 15:57-19:2xZ, found by hand from lane.jsonl); the hand-in of a tier repair records it under the batch that filed it (check-<n> r<n>) and the tier reads it, a test replaying r603's keying
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
