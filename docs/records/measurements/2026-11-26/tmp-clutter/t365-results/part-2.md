# Why the guard crate's tests take three times as long under the default temp directory (feature 451 T365, measured 2026-11-26) - part 2 of 2

Part 2 of [t365-results.md](../t365-results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## 4. The levers, priced

Per-day figures are section 2's estimate. "Reuse" answers the GM's disk principle: would it delete anything a later run could have
used.

| lever | saves a call | saves a day | risks | deletes anything reusable |
|---|---|---|---|---|
| A. `sweep_dead` once a process (all tags in the one listing), not once a `TempDir` | 508 of 509 listings in the guard test binary: 5.3 s to about 2.1 s by hand; 20 ms of `file-scale --selftest`'s 40 | about 4 s (the self-test); the by-hand runs, uncounted | a leftover of another tag goes at the next process of ANY tag (the same dead-pid and three-hour test) | no: a dead process's `-p<pid>-` directory is reused by nothing |
| B. the helper's directories under one subdirectory (`<temp>/l7r-tmp/`), so no sweep lists the rest of `/tmp` | 14 to 16 ms to about 0.1 ms a `TempDir::new` | 40 s (the leak pin) + 7 s; makes A unnecessary for time | tests and guards that know a path by its shape (four guard tests fail when `TMPDIR` sits under a session's scratchpad); the leak pin's check of what a run left; the old-form leftovers stay where they are | no |
| C. the hook suites' leftover glob once a `make hooks-test` run, or their directories under one subdirectory | 16.5 ms a suite | 67 s, the largest | a killed runner's leftovers wait for the next full run | no |
| D. the scratch sweep's `/tmp` rule widened from `t<N>...` and `tmp.*` to every top-level entry of this uid idle past a threshold, named caches excepted | at most 11 to 13 ms a listing (16 down to the 2.5 ms floor), and only where B and C are not built | at most 90 s, 0 s beside B and C; frees up to 4.9 GB (everything outside `claude-1000/`) | removing what a session still means to read; a decision about disk, the GM's | yes unless excepted: `l7r-check/` (bundles and verdicts read by later steps, 17 written in the last 3 hours), `l7r-dl/`, `l7r-pass/` |
| E1. the sweep at most once an interval, by a stamp file every process reads | A's 508 listings and each process's first too: 14 to 16 ms to one `stat` | 40 s (the leak pin) + 7 s, as B, with no path moved; nothing for the suites' glob | where the stamp lives; two processes sweeping at once; a dead process's directory living an interval longer | no |
| E2. the sweep detached | the caller's 14 to 16 ms, less a process started a call | nothing beyond E1; the listings still run and still contend | a process a `TempDir`, unless stamped too, which is E1 | no |
| F. a `TMPDIR` for each pool tree | everything above for a builder's own runs | at most B + C together | four guard tests fail under a `TMPDIR` whose path the guards read as scratch; a place the scratch sweep does not know | no |

Filed, each its own task of feature 451: A is T370, B is T371, C is T372, D is T374; and the three things found beside them - the
Edit hook's 342 ms (T373), the four guard tests that fail under a scratchpad `TMPDIR` (T375), the stop-handler test's leftovers
(T376). E1 is T377 (the alternative to B: build one of the two), and E2 (T378) and F (T379) are filed as priced and dominated, to be withdrawn
when the others land. A, with either B or E1, and C together take the whole estimate.

## What these measurements changed outside this directory

- NOTHING was removed from `/tmp` by hand, and the helper's sweep removed nothing: the `-p<pid>-` names in `/tmp` were the same 30
  before and after (the timing loop's tag matches nothing; the guard tests' tags matched no leftover).
- THE DAY'S SCRATCH SWEEP RAN, started by this measurement. The one UserPromptSubmit call made under the shim (23:03:17Z) found
  the sweep's stamp more than a day old and started it, as the next real prompt of any session would have: 92 removals, 0.5 MB - 87
  finished task outputs idle past 24 hours and 5 finished sessions' scratch directories, all under `/tmp/claude-1000/`, none at
  `/tmp`'s top level (`t365-sweep-side-effect.txt`, every path in `t365-sweep-removed-paths.txt`). Its guard-log records went to the
  measurement's own `GUARD_LOG_DIR`, not the real guard log; those two files are their only copy.
- THE EVENT LOG gained 130 lines of session `t365-measure-0000` in `451-time-retro-and-efficiency.jsonl` (the timed hook calls).
- `make static` was started under the shim to count its listings and STOPPED when it reached its coverage step, which the first tier
  does not run: about four minutes of load on the machine, nothing left behind.
- Four tests of the guard crate fail when `TMPDIR` is a directory under a session's scratchpad
  (`/tmp/claude-1000/<slug>/<session>/scratchpad/...`) and pass under `/tmp` and `/tmp/t365-tmp/e`: the first three timings were
  taken that way and discarded. Filed.
