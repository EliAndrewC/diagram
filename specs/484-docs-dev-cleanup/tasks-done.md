# 484-docs-dev-cleanup - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T01 (measurement) the inventory: metadata for every docs/ and dev/ path, capped peeks, the one-page table for the GM, under the 2,500,000-token budget and the 25% soft cap (plan D1-D3)
      research: rendering
      verify: DONE. landed in batch T02+T01: 484 T02: l7r-gate check md-size, the 20,000-byte bar on the .md a change touches, built and run by hand, not armed; its check-md-size row in scripts/tool-registry.json (repair r354); 484 T01: the docs/ and dev/ inventory - 2,141 paths under 29 rows, the table for T03 - landed by the lane, batch lane-307
- [x] T02 (fix) the size check built, not armed: l7r-gate check md-size in the checks crate - the 20,000-byte bar, the baseline ratchet, the roll-over list - run by hand and in its tests (plan D5)
      research: rendering
      verify: DONE. landed in batch T02+T01: 484 T02: l7r-gate check md-size, the 20,000-byte bar on the .md a change touches, built and run by hand, not armed; its check-md-size row in scripts/tool-registry.json (repair r354); 484 T01: the docs/ and dev/ inventory - 2,141 paths under 29 rows, the table for T03 - landed by the lane, batch lane-307
