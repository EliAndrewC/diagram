# Plan - feature 528: the process decisions made since the idents were assigned

Each task documents one group of the survey's findings, by `findings/how.md`.

<!-- plan-archive: T03 to T12 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T12 Approach (checklist part A)

1. **The goal, in the world.** Someone changing how a conversion is closed out reads one card that says what was chosen and why, and finds
   it from the script, the agents and the hand-in's code.
2. **The constraints.** `findings/how.md`; `docs/process/process-format.md`'s rules; no tool's behavior changed; a light tree, where
   nothing compiles.
3. **Where each comes from.** G: the GM, 2026-12-24, this feature's `request.md`: "Document the current state of it, and then do the
   annotation in the code and in the documentation". O: `how.md` and the light tree's limit.
4. **Do they describe the world here?** Yes: each site was opened. A rule's reason is from its task's line, the GM's words in the
   feature's request, the audit entry or the site's own comment, whichever states it; not every task's plan section was read.
5. **The order.** The rules placed, then cited, then the files written, then `refs.json`.
6. **The exits.** Green: the ident check and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One commit.
9. **Done, measured.** `check process-idents --of CLOSE_OUT_RUN_BY_SCRIPT` finds no problem (observed 2026-12-25), and all 13 lines of the group
   file hold an outcome.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.


### T57 repair r720 (snapshot check-4000 red in rust/guard/builders test, develop red there alone)

- **Approach**: the red tests, all of `last_run_hooks` (`rust/guard/builders/src/guards/last_run_hooks/tests/decisions.rs` and `e2e.rs`; both files last
  changed by T57, comments alone, the cases themselves being 491 T25's) read a warning of `awk` in the answer of `scripts/gates/last-run.sh`.
  **The cause**: `among`, the script's test of whether a file is code or stands beside it, hands `awk` its two patterns by `-v`. `awk` reads
  escapes in a `-v` value before the pattern is one. `mawk`, the container's `awk` until 2026-12-25 11:50, leaves the unknown escape `\.` as
  it is; `gawk`, installed then and `awk` since, makes it a bare `.` and warns. So the fault is the script's, and it is more than the
  warning: under `gawk` a dot in a placed name takes any character, and `rust/a/CLAUDE-md` would be no code.
  **The fix**: the two patterns reach `awk` by its environment (`ENVIRON`), whose values no `awk` reads escapes in. Nothing is asked of which
  `awk` the container has, and no warning is hidden.
  **Its test**: `a_file_is_code_unless_it_is_placed_beside_it` also asks two names with another character where a placed one has its dot
  (`rust/a/CLAUDE-md`, `rust/a/guide/1-md`), which are code. The red tests stay as they are otherwise.
  **Every other site**: observed 2026-12-25, method: every `awk -v` that `git grep` finds in the Makefile and the shell scripts read by hand,
  and 85 `awk` programs of `scripts/` and `tests/hooks/` parsed by `gawk`. No other `-v` hands over a pattern (they carry numbers, times, keys,
  paths and names), and no program run there holds an escape `gawk` warns on.

  Rule unchanged: CHECK_OUTLIVES_ITS_CALL - what counts as code and what stands beside it is what its rule says already.

### T57 Approach (checklist part A)

1. **The goal, in the world.** A builder's check is followed, kept or started over by the files it really reads, whichever `awk` the container
   has, and develop is green again.
2. **The constraints.** What `among` answers for every path stays what it was under `mawk`; `last-run.sh` prints nothing of its own beside
   its answers.
3. **Where each comes from.** O: the gate's output (`check-4000.log`, `check-4000-develop.log`), `/var/log/apt/history.log` for the install,
   and one pattern given to both programs each way. The constraints are the existing tests' own assertions.
4. **Do they describe the world here?** Yes: `gawk -v` was seen to take `axb` for `^a\.b$` and warn; by `ENVIRON`, `gawk` and `mawk` both take
   `a.b` alone.
5. **The order.** At once: the promotion to develop waits on it.
6. **The exits.** Green: the crate's tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/builders"` green with `gawk` as `awk`.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** It breaks a check: the correctness tier's test of this crate, on develop and staging alike.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
