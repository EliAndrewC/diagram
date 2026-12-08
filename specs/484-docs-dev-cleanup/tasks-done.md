# 484-docs-dev-cleanup - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T01 (measurement) the inventory: metadata for every docs/ and dev/ path, capped peeks, the one-page table for the GM, under the 2,500,000-token budget and the 25% soft cap (plan D1-D3)
      research: rendering
      verify: DONE. landed in batch T02+T01: 484 T02: l7r-gate check md-size, the 20,000-byte bar on the .md a change touches, built and run by hand, not armed; its check-md-size row in scripts/tool-registry.json (repair r354); 484 T01: the docs/ and dev/ inventory - 2,141 paths under 29 rows, the table for T03 - landed by the lane, batch lane-307
- [x] T02 (fix) the size check built, not armed: l7r-gate check md-size in the checks crate - the 20,000-byte bar, the baseline ratchet, the roll-over list - run by hand and in its tests (plan D5)
      research: rendering
      verify: DONE. landed in batch T02+T01: 484 T02: l7r-gate check md-size, the 20,000-byte bar on the .md a change touches, built and run by hand, not armed; its check-md-size row in scripts/tool-registry.json (repair r354); 484 T01: the docs/ and dev/ inventory - 2,141 paths under 29 rows, the table for T03 - landed by the lane, batch lane-307
- [x] T15 the tier review of batch lane-307: finding f377 (edge, on 983b761924, 484 T02; carried, not fixed in place, 468 T165) - In `md_size::cli`, `--base <rev>` resolves the rev with `git_text(rev-parse)`, which returns "" when git fails. So an unresolvable `--base` silently falls back to `touched(root, "HEAD")`, and `raised()` skips the ratchet. A committed .md grown past the bar, or a raised baseline row, then passes with exit 0 instead of being refused. Fix: when the rev given to `--base` does not resolve, return `Outcome::usage` (code 2) naming the bad rev, and add a test for it. The default base, used when no `--base` is given, does the same as question_size and is not part of this finding.
      research: rendering
      verify: DONE. landed in batch 477:T163+484:T15: 484 T15: check md-size refuses a --base that resolves to no commit, a usage (code 2) naming the rev, not a silent pass (f377) - landed by the lane, batch lane-308
- [x] T17 question-size's --base falls back silently as md-size's did before 484 T15: rust/gate/crates/checks/src/checks/question_size.rs:190-197 resolves the rev with git rev-parse, an unresolvable one yields an empty string, so the check quietly runs on the touched files - refuse it with exit 2 naming the rev
      research: rendering
      verify: DONE. landed in batch 477:T164+484:T17: 484 T17: check question-size refuses a --base that resolves to no commit, a usage (code 2) naming the rev, not a silent run - landed by the lane, batch lane-309
