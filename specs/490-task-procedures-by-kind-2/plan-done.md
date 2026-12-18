# 490-task-procedures-by-kind-2 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-18 -->
### T51 (the opening check had no verdict to take where the stopping rule ends by `new_ground_fixed`)

- **Approach**: `builder-brief`'s opening check takes a process-format verdict whose findings are all new ground, once their fix
  is committed. `make procedure-close` has passed that verdict since 485 T13 (`close.rs`, `format_refusal`); the opening check
  (`builder_brief/procedure.rs`, `passes`) took only a 0-finding reply or an arbiter's ruling. Observed 2026-12-18 in
  `<git common dir>/l7r-process-format/`: 490 T01's `REVIEWER_CALIBRATION` ran 8, 5 and 3 BROKEN, run 3 all new ground, and its
  brief needed an arbiter's accept.
  - The class is read by one reader. `close.rs` gains `new_ground_run(common, ident, text)`: the run and each finding's file for a
    verdict on the ident's newest bundle, two bundles or more before it, every finding new ground by the `new_ground` that
    `format_refusal` uses; None otherwise. The bundle listing the two share is pulled out as `Runs`, `earlier` and `bundles`;
    `format_refusal`'s refusals change only as T53's item below says.
  - The fix stands (`new_ground_stands`) where each finding's file has a commit at the tree's base (`staging` at staged, else
    `HEAD`) authored after the bundle's time. The author's time, since a cherry-pick or merge keeps it. The words found are not
    asked gone: a fix adding a missing bullet leaves them, as run 3's second finding did. What it cannot see: whether that
    commit answered the finding, which the session applying the stopping rule judges, as at `procedure-close`.
  - It holds for a verdict saved beside its bundle and for the close-out's copy under `l7r-close-out/`, as a 0-finding reply does.
  - Chosen over the task line's other way, the stopping rule writing a passing record: no command runs that step, so the record
    would be a hand-written file saying "passed", checked by nothing.
  - The refusal names the third way, and `process-format.md`'s `new_ground_fixed` says which commands take the verdict.
- Built here: T53 - `new_ground` classes each passage a `WORDS:` line quotes (`"a" and "b"`, or joined by a comma or semicolon)
  alone, a finding new ground only where every passage is. Read as one string the pair stood in no bundle, so text an earlier
  run saw passed as a fix's. `make procedure-close` and the opening check share the reader, so both now send it to the
  arbiter (`old_text_to_arbiter`); a quotation inside one passage is no second passage.
- Red first (2026-12-18, `make rust-test CRATE=rust/gate/crates/task ONLY="builder_brief::tests::procedure"`): 10 passed, 2
  failed on the old code (the new case, and the refusal's text); 12 passed after. The new case also holds the refusals: a second
  run's verdict, a fix older than the bundle, uncommitted or on another file, a finding on text an earlier run saw, a newer
  bundle unjudged, and a run directory naming no time.
- Red first for T53's part (2026-12-18, `make rust-test CRATE=rust/gate/crates/plan ONLY="plan::procedure::close"`): 24 passed, 2
  failed before `new_ground` changed (`a_third_run_whose_findings_are_all_new_ground_passes`,
  `a_new_ground_run_gives_its_run_and_each_finding_s_file`); all pass after.

### T51 Approach (checklist part A)

1. **The goal, in the world.** A conversion whose format runs ended as the stopping rule says is briefed with no arbiter ask.
2. **The constraints.** 485 T44's format-first check; `process-format.md`'s `fix_rounds`, `third_run_classed`,
   `new_ground_fixed` and `old_text_to_arbiter`; plan D4 of 485 (the opening check has no escape).
3. **Where each comes from.** G: 485 US8 scenario 6's stopping rule, as `process-format.md` carries it. O: the commit test, ours.
4. **Do they describe the world here?** Yes: T01's format runs (observed 2026-12-18, method: their verdict files read) are the case `new_ground_fixed` describes.
5. **The order.** Before the next conversion's brief; after nothing.
6. **The exits.** Green: the new case and both crates' `make builder-checks`. Red: recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first case passes; every refusal the check gave before stands.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the opening check: the stopping rule's own ending was refused, costing an arbiter ask.

**Found and left?**

- `close.rs`'s classing of a `WORDS:` line quoting two passages, which passed text an earlier run saw without the arbiter:
  fixed here (T53, above).

**Performance work?** no

**Decided by a measurement?** no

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

<!-- plan-archive: archived 2026-12-18 -->
### T51 repair r619 (check-3113 red on checks' regex_scans: a regex split that skipped its errors)

- **Approach**: the correctness tier's snapshot check-3113 went red on one test,
  `checks::documents::regex_scans::every_regex_is_built_unlimited_and_every_scan_ends_on_its_error`, which named one site:
  `close.rs:217`, T51's own line splitting a `WORDS:` line into its passages (`JOINED.split(words).flatten()`; observed 2026-12-18,
  method: `/diagram/.git/l7r-lane/attempts/check-3113.log`). A `fancy_regex` split repeats an error without advancing, so
  `.flatten()` over it can spin forever (449 T185).
  - The fix: the split ends on its first error, `.map_while(Result::ok)`, the form the check asks. `JOINED` was already built
    by `sections::re`, its step limit lifted, so no line that classed before classes otherwise now.
  - T51's work is otherwise as it was reviewed, put back on `staging` unchanged.
- Red first: the test that went red is the case. Old code: 526 passed, 1 failed (the log above, observed 2026-12-18); after: 527
  passed, 0 failed (observed 2026-12-18, method: `make builder-checks CRATE="rust/gate/crates/checks rust/gate/crates/plan"`).

**Found and left?**

- `make builder-checks` runs the checks crate's whole-tree source scans only where `CRATE=` names that crate, so T51's hand-in, which
  named the plan and task crates, met `regex_scans` first at the correctness tier: an ejection and this repair. Not fixed here:
  it changes the first tier every builder runs, a change with its own test and timing, and T51 waits on this repair alone. Filed as
  T55; lands before T06.

**Performance work?** no

**Decided by a measurement?** no

### T51 Approach (checklist part A)

1. **The goal, in the world.** T51's opening check reaches `develop`, and no verdict file can hang it.
2. **The constraints.** 449 T185's two rules for every regex of the Rust tools, held by `regex_scans.rs`.
3. **Where each comes from.** O: 449 T151's and T194's hangs, in that file's header.
4. **Do they describe the world here?** Yes: the split is a `fancy_regex` one.
5. **The order.** Before T51 is promoted again; after nothing.
6. **The exits.** Green: the named test and both crates' `make builder-checks`. Red: recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The checks crate's tests all pass, 527 of 527.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the check that ejected T51 from `staging`.

<!-- plan-archive: archived 2026-12-18 -->
### T01 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-18 -->
### T56 (a session's commit about a task was read as the task's own at its close-out)

- **Approach**: `carries` (`rust/gate/crates/plan/src/plan/procedure/close/scope.rs`), which `commits_of` asks of every commit
  subject for `make procedure-close` and `make procedure-take`, no longer takes two forms that speak about a task: its possessive
  (`490 T01's pre-brief format runs ...`, either apostrophe) and its filing (`490 T01 filed ...`, `filed` a whole word).
  - Observed 2026-12-18, method: `git show` of the two commits: 72a9aae008 and a8ab051d59 carry that possessive and add rows to
    `docs/records/review-ledger/2026-12-37.md`, so T01's close-out was refused as out of scope and waived by an arbiter's ruling
    (`ask:490-T01-close-scope`).
  - A `file-staged: ...` subject opens with no task, so it was never read; the test now holds that.
  - Chosen over the task line's other way, the form `T01:` alone: the history's work commits also take the forms `T01, T02:`,
    `T01 repair r619:`, `T01 fix-up r524:` and `T01 handed in by hand` (`git log --all --no-merges` subjects, 2026-12-18), and
    a strict form would drop them unread. What is not known to be about the task is still read, so a wrong guess refuses a
    close-out rather than passing a change nobody checked.
  - What it gives up: a work commit titled with a possessive (`485 T02's check-procedures gets its tool-registry row`) is not
    read by its subject. One handed in is still read from its hand-in ref, whatever its subject, while that ref stands.
- Red first (2026-12-18, `make rust-test CRATE=rust/gate/crates/plan ONLY="plan::procedure::close::scope"`): 13 passed, 1 failed
  on the old code (`a_session_commit_about_a_task_is_not_the_task_s_own`, four subjects wrongly carried); the crate's 371 pass
  after. The case also holds that T01's own commit of the same ledger file is refused still.

### T56 Approach (checklist part A)

1. **The goal, in the world.** A conversion's close-out is refused for its own changes, never for a session's records about it.
2. **The constraints.** 485 plan D6 (the diff held to the opening check's scope) and T21 (a carried commit found by its subject).
3. **Where each comes from.** O: 72a9aae008 and a8ab051d59, above; D6 and T21: 485's plan.
4. **Do they describe the world here?** Yes: the subjects were read from this repository's history.
5. **The order.** Before the next conversion's close-out; after nothing.
6. **The exits.** Green: the red-first case and the crate's `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first case passes; every subject the old tests carried or refused is ruled as before.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the close-out's scope check: a file the task never touched was refused as the task's.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-18 -->
### T56 repair r621 (snapshot check-3124 red in rust/gate/crates/land test)

- **Approach**: check-3124 (`2aa7ca684e`) and develop `4657c9e369` alone are red on one test, `land::eject_revert::tests::ledger_readers::no_reader_of_the_review_ledger_takes_a_row_as_a_task_s_state`. It pins every non-test source under `rust/` whose text holds `review-ledger` in `LEDGER_READERS`, each with what it reads the rows for. T56 (`ab0cced003`) put the word in a comment of `rust/gate/crates/plan/src/plan/procedure/close/scope.rs` (above `carries`: "whose review-ledger rows refused T01's close-out") and wrote no row for it; the pin is the land crate's test, not the plan crate's. Fix: the missing row, "no row read: ... named in a comment", in the form `builder_tree/settled.rs`'s row already has. `scope.rs` reads git diffs and paths, never a ledger row, so the pinned rule (no row taken as a task's state) holds. Not done: a scan that skips comment lines, because `take_main.rs`, which does merge the ledger by its rows, names it in a comment alone and would leave the pin unseen. Red-first: the gate's own run of the old test, 862 passed, 1 failed (`/diagram/.git/l7r-lane/attempts/check-3124.log`).

### T56 Approach (checklist part A)

1. **The goal, in the world.** The land crate's tests green on develop and staging, so the correctness tier promotes again.
2. **The constraints.** The pin keeps its rule and its reach (461 T136, plan D21 step 3's rule (v)); T56's behavior and comment unchanged.
3. **Where each comes from.** O: the gate's output (`check-3124.log`: the found list holds `procedure/close/scope.rs`, the pinned list does not, no other difference); the test's own header, which says to write a new reader's row after reading what it reads the rows for.
4. **Do they describe the world here?** Yes: `scope.rs` has one match, a comment line; no code line of it names the ledger or `ledger::folder`.
5. **The order.** One row, one commit.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/land"` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The land crate's tests in `make builder-checks CRATE="rust/gate/crates/land"`, 2026-12-18: 863 passed, 0 failed (862 and 1 on the old list); the crates built on it checked clean.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A defect of the record the test keeps (a file naming the ledger with no row), not of the map; fixed at its cause, the missing row.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

