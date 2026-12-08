# UNRELATED_HISTORY_REFUSED: a clone on a rewritten history is refused, never merged

## The decision

A clone with no commit in common with `origin/main` - one still on a history that was rewritten - is stopped at sync-in and at the push and told to start again from a fresh tree, never merged, since merging two unrelated histories brings back every file the rewrite dropped. Feature 301, FR-019.

## Its guards

| rule | mechanism |
|---|---|
| **A CLONE ON A REWRITTEN HISTORY IS REFUSED, NEVER MERGED** (feature 301 FR-019): after the scrub rewrote main's history, a clone still on the old one would merge two unrelated histories on its next pull and bring every dropped file back | `refuse_unrelated_history` in [`scripts/sync-with-main.sh`](../../../scripts/sync-with-main.sh), at sync-in and at the push: no commit in common with `origin/main` stops the sync and names the remake, a fresh worktree from `origin/main` (476 T98: a re-clone before the develop branch layout); case 11 of `tests/hooks/test-sync-with-main.sh` |
