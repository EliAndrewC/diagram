# 490-task-procedures-by-kind-2 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-18 -->
<!-- plan-archive: archived 2026-12-18 -->
### T54 (490 T01's close-out stopped at step 3: the runner gave the whole none-owed line, not the word `NONE`)

- **Approach**: `.claude/workflows/close-out.js` reads "none owed" from what the command printed as well as from the word `NONE`.
  - The triage step (step 3): a runner's reply whose `line` or `text` carries `TRIAGE=/<path>` is a triage owed nothing, and the
    path is taken from either field. `make claims-triage KIND=process` prints `TRIAGE=` on its none-owed line alone
    (`rust/gate/crates/claims/src/claims/process.rs`), so a bundle owed is never read as none. A bare `NONE` naming no path still
    stops at step 3 (485 T157).
  - The drift step (step 4), the same test on the same kind of reply: `make claims-bundle`'s line `no claim citing <IDENT> owes
    process-drift` in either field is none owed, as `NONE` is.
  - The runner's agent file and the two prompts stand: they ask for the word, and the script no longer depends on it.
  - A resume that replays the stopped run's cached runner reply reads that reply as none owed, so it goes on.
  - Red-first, measured 2026-12-18 with `make rust-test CRATE=rust/gate/crates/reviews ONLY="reviews::wait_reply::close_out_dry"`:
    `a_none_owed_is_read_from_the_command_s_whole_line` failed on the old script (1 of 8, claims-triage dispatched) and, with the
    triage step alone fixed, failed again (1 of 8, process-drift dispatched); 8 of 8 pass after. The test also holds that a bundle
    owed is still judged at both steps.

### T54 Approach (checklist part A)

1. **The goal, in the world.** A close-out whose ident owes no triage or no drift check goes on to its record, however the runner
   words the none-owed line.
2. **The constraints.** 485 T157's rule that `make procedure-close` is handed the recorded reply's path, never `NONE`; a bundle
   owed is always judged.
3. **Where each comes from.** O: the task line (run wf_c117bd39-9b2, 2026-12-18) and `claims/process.rs`'s printed lines.
4. **Do they describe the world here?** Yes: the red test returns the command's printed line and reproduces the dispatch with no bundle.
5. **The order.** None: no other task's work is needed first.
6. **The exits.** Green: the dry-run tests and the crate's checks pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The red-first counts above; `make builder-checks CRATE=rust/gate/crates/reviews` green, 2026-12-18.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The close-out stopped with its judge refusing (NO BUNDLE), and a resume replayed the stop.

**Found and left?**

- The drift step's none-owed test had the same fault: fixed here. Both instances observed 2026-12-18, method: `grep -n "line === 'NONE'"` over close-out.js, two sites.

**Performance work?** no

**Decided by a measurement?** no

