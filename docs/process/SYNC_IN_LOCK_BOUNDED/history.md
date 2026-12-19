# SYNC_IN_LOCK_BOUNDED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/process/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "ONE READING OF A SPEC'S VERDICT (feature 442): the review " (line 11). Cited by `scripts/sync-with-main.sh`.

## 2026-12-18

Extended by feature 494 T45: the fetch of GitHub leaves every prompt and the staged coordinator's edit hook, and is bounded on any other tree's edit hook. The GM, 2026-12-19: "Why are we doing a git fetch on a user prompt submit? That seems inefficient". Two prompts of 2026-12-18 stood in an unbounded fetch past the hook's 60 s timeout (23:41:46Z, 59.2 s; 00:52:34Z the next day UTC, never ended); of 290 hook fetches the median was 0.26 s and no other passed 10 s. The correctness tier's direct push, whose render waited for the next prompt, starts it itself (`sync-with-main.sh mirror`). Tests: cases 35 and 46 to 48 of `tests/hooks/test-sync-with-main.sh`.
