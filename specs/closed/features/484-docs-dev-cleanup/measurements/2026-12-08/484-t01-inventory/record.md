# 484 T01: the inventory pass - commands, figures, budget

Pass commit e78b1eefbb (`commit.txt`), pool tree /diagram/.worktrees/b1, 2026-12-08. The table is `table.md`.

## Commands (run in the tree; all read-only but for their outputs in this folder)
- `inventory.sh <tree> <outdir> <scratch>`: per-path metadata `paths.tsv` (header `paths.header`) and references `refs.tsv` (D1, D3).
- `summary.sh <outdir>`: `summary.tsv`, one line per folder of 20+ files or loose file (95 lines).
- `peek.sh <file> [small]`: the capped peek; `split.sh <outdir>`: `measurements-units.tsv`, `appended-md.tsv`.
- `spent.sh <transcript>`: the pass's tokens (D2's fold). Over-bar list `over-bar.tsv`; ignored and untracked `untracked-in-diagram.txt`.

## Figures
- Paths covered: 2,141 of 2,141 (2,095 tracked docs/ and dev/ files, 46 ignored in dev/placement-stages/), 95 rows in the summary,
  29 rows in the table. The spec's counts at 878ed5a016 (docs 28 tracked, dev 2,067 + 46) match: docs 28 + dev 2,067 = 2,095.
- .md over 20,000 bytes in docs/ and dev/: 45 (spec: 45 at b26fba943b).
- dev/measurements: 149 units; 5 (43 files) cited by an ident folder, 142 (1,129) by a decision entry, 1 by code, 1 by specs only.
- Known answers (D3): review-ledger.md found in arbiter/bundle/reviews.rs (built) and guard/shared/src/coordinator.rs (whole and
  built); dev/rust-gate found in cohort/src/cohort.rs (whole, a writer). All three held.
- Peeks: 87 loose files and 24 samples (8 folders x 3: oldest, middle, newest by last change), 90,205 bytes, read in ONE batch.

## Budget (D2): tokens are input + cache creation + cache read + output, folded by message id
| reading | calls | tokens | meter (7-day) |
|---|---|---|---|
| before the pass | 0 | 0 | 20% |
| at the first spent reading | 9 | 426,521 | - |
| after the metadata summary | 15 | 855,750 | 20% |
| after the peek batch | 19 | 1,245,423 | 20% |
| after the table | 21 | 1,525,629 | 20% |
| at the end | 22 (before the hand-in) | 1,671,097 | 20% |
Budget 2,500,000 (GUESS) and soft cap 25%: neither reached. Per call the cost was the context re-read (about 47,000 a call at the
start, 130,000 by the table), so the pass's tokens are set by its calls, not by what it reads once: the 90 KB of peeks cost about
35,000 tokens once and then rode in every later call. The next pass's lever is fewer calls, not smaller peeks.

## Deviations
- The peek: .md files gave their non-blank first 40 lines capped at 1,200 bytes (the spec's cap is 2 KB) plus 30 headings cut to 90
  characters; data files their first 2 lines at 200 characters; a sample 500 bytes and 10 headings. All under US1's caps.
- One batch of 111 peeks, not batches of 12 (D2's GUESS): each call re-reads the whole context, so 10 batches would have cost about
  9 calls more, about 1,000,000 tokens. The budget and the meter were read before and after it.
- D2's tag `484-T01-pass-<commit>` was not in the brief: the transcript was found by its first record's `BUILDER-BRIEF 484 T01`.
- The writer test (D3) is noisy: 1,044 code files carry a write marker; a row's writer is evidence beside its peek, not alone.
