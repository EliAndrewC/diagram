# 527-lane-builder-followups-17 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-25 -->
### T16 (503 T42 held entries 2.12 and 2.15 because MEASURED_MAX_BUILDERS was not converted; 523 T08 has converted it since)

- **Approach**: entries 2.12 (the host's io is reported, not deciding, 2026-12-05) and 2.15 (the parallel builders the measurements
  support are pre-approved, 2026-11-26) of `docs/gm-rulings/part-2.md` are copied whole into `rulings-2026-12-05/part-2.md` and
  `rulings-2026-11-26/part-2.md` of `specs/503-top-level-tidy/`, and compared by script on 2026-12-24: the same. The card says each:
  `count_recorded`, that a count the measurements support is set unasked; `stepped_by_sampler`, that a reading measured to tell nothing
  of the builders' speed is only reported. `history.md` has an entry for each, naming its dated file.
- **The kill by the memory guard**: `count_recorded`'s words that it sends a count back come out of the card and `why.md`. Cause: 516 T80
  wrote the trial's own bound as part of the GM's ruling. The other places with the same cause, found by `git grep` for the guard over the
  decision's folder: `ident.json`'s trigger and the reading advice in `measurements/CLAUDE.md`, both mended. Left: the dated records of the trial
  (`docs/process/process-decisions/part-8.md`), which say what was decided then. No code reads such a rule: no count is moved by a kill.
- **Pointers**: the documents that sent a reader to `docs/gm-rulings.md` for these entries name the dated files, and their lines in
  `specs/503-top-level-tidy/sorting/rulings-a.md` say they are moved. The source entries stay until 503 T73.

### T16 Approach (checklist part A)

1. **The goal, in the world.** The GM's words on both stand in dated files that outlive `docs/gm-rulings/`, and the decision says his rules
   and none that is not his.
2. **The constraints.** His words copied whole (503 FR-018); no file of the decision quotes him; the source stays until 503 T73.
3. **Where each comes from.** G: his words of 2026-11-26, 2026-12-05 and 2026-12-24 (RN-255); O: the sorting of 503 T26.
4. **Do they describe the world here?** Yes: the knob `host-io-report-only` is on, read by `make tiers` on 2026-12-24.
5. **The order.** After the decision's conversion, before 503 T73.
6. **The exits.** Green: the comparison says the same, the card has the rules and the history names the files. Red: what failed
   recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The comparison's `same`, twice.
10. **Before moving a constant.** n/a: no count, line or setting moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Unmended, the card tells a session to lower the count at a kill, which hides the fault that caused it, and 503 T73
    would delete both entries.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T16 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none new: the words of both entries copied and compared the same, measured 2026-12-24 (a script comparing the copies)
2. **The population and the share sampled.** entries 2.12 and 2.15 of docs/gm-rulings/part-2.md, both
3. **What it must run before.** 503 T73, which deletes docs/gm-rulings
4. **What is left and where filed.** Nothing left.

<!-- plan-archive: archived 2026-12-25 -->
### T15 (a page tree that merged staging itself could not be filed: the replay left its merge out, 2026-12-24)

- **Cause**: `brought` (`rust/gate/crates/land_filing/src/file_staged.rs`) takes a tree's own hand merge of `staging` only while that merge
  holds `staging`'s tip. Any commit on `staging` after the merge, and it moves about once a minute, sends the filing to the replay
  (`replay.rs`), which leaves every merge out and picks each older commit onto the tip. A commit the merge had settled then conflicts again.
  The stop's advice, merge by hand and file again, is right only if nothing moves in between, so sessions repeated it.
- **Seen**: pages3's `f8cf6f6a7f` and `f9d7a140c5`, both stopped on question 0268, in `run-f523c205.log` and `run-7068f960.log` of the
  page sessions' logs, 2026-12-24.
- **Approach**: the replay stays first. Where it stops on a conflict and the tree merged `staging` in since it left it, the filing asks git's
  merge of the tip and the tree's HEAD (`git merge-tree --write-tree`, the merge the stop tells the session to make). A clean one is
  committed with the tip as first parent and HEAD as second, as a tree that holds the tip off its line is filed today. A conflict leaves the
  stop as it is.
- **Bounds**, each keeping today's stop: a tree that never merged `staging` in (its merge base with the tip is on its own first-parent
  line); a tree whose HEAD holds commits of `develop` or `main` the tip lacks, which the replay never brings.
- **What runs after it is unchanged**: the archive and roll-over writer, the taken task ids, the register, the hold-back, the coverage and
  the swap judge the merged commit as they judge a hand merge.
- **Every site with this cause**: `brought` is the one place a filing is laid on `staging`, for `make file-pages`, `make file-staged` and
  the filing from a held tree, so all three take it. `replay::nothing_own` and the hand-in pick no history of a tree that merges by hand.
- **Measured** on the ten stopped filings in the page sessions' logs of 2026-12-24, by `git merge-tree` of each HEAD with `staging`'s tip at
  its log's last write (the reflog): every HEAD held a merge of its own; five come out clean (`f8cf6f6a7f`, `f9d7a140c5`, `6663b03949`,
  `2f360adcaf`, `b1585166f0`) and five conflict with what `staging` took after the merge, which still needs a hand.
- **Tests**: a page tree whose merge settled a conflict, `staging` moved since, files with the settled text, the tip first and the tree at
  the new tip; the same with a real conflict since, with no merge, and with a commit of `develop`'s, stops with `staging` unmoved; the flow
  test gains the first case.

<!-- plan-archive: archived 2026-12-25 -->
### T33 (the close-out refuses the make-targets page the hand-in itself wrote; found closing out 524 T58, 526 T07)

- **Approach**: `out_of_scope_at` in `rust/gate/crates/plan_procedure/src/procedure/close/scope.rs` passes `docs/generated/make-targets.html` where the
  same change also touches the `Makefile`. (a) The cause: the hand-in writes the page into any commit that changes the Makefile
  (`land_hand_in`'s `hand_in/page.rs`), but the scope rule's list of what the hand-in writes (the citation baseline, other idents' `refs.json`, the
  ledger's month files) never named it, so it was read as a hand edit with no citation. Seen on commit e029ccf0f5 (observed 2026-12-25, method: `git show`): one
  citation line of the Makefile changed, and the page's diff held two rows that an earlier Makefile change had left stale, so the page moves even for a
  comment. (b) The other places with that cause: the two files that write generated records into a hand-in's commit were read (observed 2026-12-25, method: read whole): `page.rs` writes this page
  alone; `generated.rs` writes the `refs.json` lists and the claims index, both in scope already. The hand-in's own scope question
  (`at_hand_in`) reads the same function, so a resumed hand-in holding the page is mended by the same line.
- **What still refuses**: the page with the Makefile untouched (nothing writes it then), and any change of the Makefile beyond comments, which is read
  as before. The page's text is not compared with what `make docs` writes: the plan crate does not build on `cohort`, which holds the writer, and the
  push's `make-docs` row refuses a stale or hand-edited page.
- **Rule**: none changes. PLAN_REVIEWED_BEFORE_TICK's `reviewer_records` says records a make target writes are in scope; the code missed one.
- **Test**: `the_make_targets_page_is_in_scope_beside_the_makefile_alone` commits three conversions in a scratch repository and asks the close-out's
  own reading: the page beside a citation change passes; the page alone is refused; the page beside a recipe change is refused for the Makefile.

### T33 Approach (checklist part A)

1. **The goal, in the world.** A conversion that cites its ident in the Makefile can be closed out; today it cannot, whatever its builder does.
2. **The constraints.** PLAN_REVIEWED_BEFORE_TICK's `reviewer_records`: a conversion changes comments alone outside its ident's directory, and records a make target writes are in scope.
3. **Where each comes from.** O: the task line, filed from the refused close-out of 524 T58, and the commit itself.
4. **Do they describe the world here?** Yes: the commit's Makefile change is one comment line, and its page change is the hand-in's own write.
5. **The order.** No task waits on it.
6. **The exits.** Green: the test above and the crate's suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The test's cases pass on the new code.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a
12. **Before any fix.** `make procedure-close` refuses a sound conversion, and its only way past is an arbiter's ruling.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
