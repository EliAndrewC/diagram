# What the slow guards waited on (502 T40, 2026-12-22)

Load average 60 to 90 on 22 processors throughout, the machine's ordinary builds running.

**The day before the fix** (`~/.claude/guard-log/stop-timing.tsv`, PreToolUse rows at or past 1 s, 2026-12-22T00:00Z to 19:15Z):

| guard | rows | minutes | longest, s |
|---|---|---|---|
| check-bundle-hooks | 283 | 176.8 | 560.7 |
| blocked-fetch-hooks | 348 | 116.0 | 363.8 |
| record-edit-hooks | 511 | 106.2 | 279.5 |

**Not a build**: a hook's gate query has compiled nothing since 489 T01 (`rust/guard/shared/base/src/tool.rs`, `hook_query`), and
blocked-fetch-hooks asks no gate at all.

**check-bundle-hooks**: the cascade tripwire's work-tree `git diff --numstat` against the `origin/main` merge base, run while the
call held `checks-open.json`'s lock, which every tree shares. The diff alone, ten runs over four trees 2,871 to 2,903 files past that
base: 1.2 to 1.8 s warm, 4.6 to 22.2 s cold. In the log a wave's rows end about 3 s apart and grow from 13 to 69 s (pages3, 18:27:36Z to
18:29:16Z). record-edit-hooks takes the same lock on an edit, so it queued behind them.

**blocked-fetch-hooks**: for each URL of a command it read the 10.9 MB attempts log and up to 1,057 uncited pages (4.3 MB) again. The pages read
in 0.05 to 0.08 s from memory and 0.3 to 0.5 s after their pages were dropped from the cache; the log's minutes came with the disk
busy (I/O pressure 20 to 25% of the time). The disk is inferred for those rows, not traced: `strace` is refused in this container.

**Before and after** (`runs.tsv`; the hook run through `scripts/hooks/l7r-guard.sh`, develop's kept guard and then this tree's; it logs
only calls at or past 1 s):

| call | before, s | after, s |
|---|---|---|
| a command naming 1 URL, 3 runs | 9.3 the first, two under 1 | 1.1 the first, two under 1 |
| a command naming 10 URLs, 3 runs | 2.8, 3.4, 2.7 | each under 1 |
| one check dispatch, 3 runs | 6.9, 2.5, 2.5 | 13.3 (the tree's one count), 1.3, 1.1 |
| 12 check dispatches at once | 3.4 to 34.1 | 1.7 to 11.4 |

The dispatches ran in a scratch clone's linked worktree on a copy of the live 6.0 MB state. What is left of a dispatch, about 0.9 s apart
in the wave, is the state read and written whole under its lock (0.5 s of processor time a call).
