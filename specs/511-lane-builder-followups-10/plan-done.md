# 511-lane-builder-followups-10 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T09 a filing is judged from what `staging` lacks, once

- **Approach**: `make task-add` runs each check of `make quick` over what it wrote (`task_add/quick.rs`). The coordinator's trace of
  one filing, 398 s of clock and 489 CPU-seconds (measured 2026-12-23 (CPU by command read from /proc at intervals,
  `/diagram/.git/l7r-handoffs/511-T09-trace.txt`)), gives these causes, each fixed as its class:
  1. **The base.** A filing named no base, so each check read its delta from the merge base with `origin/main`, which had stood since
     2026-12-21T06:37Z, 1,847 commits and 4,740 files (observed 2026-12-23, method: `git rev-list` and `git diff` from that base). `delta_base::unchecked` (new, `core`) is HEAD's merge base with `staging`; `quick::run`
     hands it to every check in `L7R_DELTA_BASE`, as a hand-in already does. A repository with no `staging` names none, as before.
  2. **The checks that ignored a named base.** `house-style-delta` (88.9 CPU-seconds of the trace) and `question-size` asked git for main's
     merge base themselves. `delta_base::of` (new) is the one place that says a base - the one named, else main's merge base - and the
     checks that spelled that fallback out each now call it: `git grep '"merge-base", "HEAD", "origin/main"'` over the non-test code named the
     sites. Left on their own form: `spec_lint.rs`'s `touched` (it must see main's own findings, 462 T629), the claims carry, `gm_review`,
     `owed.rs` and `entry.rs`, which read a named base already and word it in their report, and the engine's `cohort.rs` and `build.rs`.
  3. **Each check twice.** A red is run again without the filing, to tell whose it is; from main's base something was always red, so all
     were run twice. The second run now asks the red checks alone (`quick::again`, both doors): a green check has no failure to compare.
  4. **Two checks that read the whole record or main's history.** `record check glossary` (86.8) searched the whole record once for each variant of
     3,105 terms; `unused` now passes over it once, looking each word up among the variants' first words. `check process-idents` read main's
     task history (`git log -p`, 13.3 CPU-seconds for the two runs, observed 2026-12-23, method: the same trace) for owed lines a filing never prints: a run whose base is named skips them.
- Validation is unchanged: it names no base, or an empty one, so `of` gives it everything main lacks, and `make quick` by hand and
  `make process-owed` read what they did. A British spelling handed in, which no hand-in asks about, is still refused there, no longer
  at the next task's filing.
- **A lost swap runs no check of `make quick` again, and no checkout** (observed 2026-12-23, method: reading `file_staged.rs`): `task-add` runs its
  checks before the filing starts, and `filed`'s loop stands inside the one scratch tree `filed_aside` made. A swap lost to another
  writer replays the filing's own commits onto the new tip and asks again what is judged against that tip - task ids, the audit register, what is held back,
  the notes' coverage - which must be asked: the new tip can hold the same task id. `land --file-staged` cost 1.1 CPU-seconds
  in the trace, its git calls beside the checkout each under a second, so nothing there is kept over a swap.
- Hand-ins share only cause 2: they name their base already.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the filing's base | `a_filing_s_checks_are_handed_staging_s_base_and_its_second_run_is_the_red_ones`, `a_filing_s_base_is_staging_s_and_validation_s_is_main_s` | n/a: tooling | none | n/a |
| the checks that ignored it | `a_named_base_leaves_out_what_was_committed_below_it` | n/a | none | n/a |
| the glossary's one pass | `a_term_nothing_uses_is_named`, its phrase, leading-mark and inside-a-word cases | n/a | none | n/a |
| no landings for one change | `landings_are_counted_from_main_s_ticked_boxes`'s named-base case | n/a | none | n/a |

### T09 Approach (checklist part A)

1. **The goal, in the world.** A filing of a few lines costs a few CPU-seconds, so the machine compiles.
2. **The constraints.** FR-011 of 451 (a line that reddens quick is refused at the filing); validation keeps its whole look.
3. **Where each comes from.** G: RN-232 (nothing waits on main or is measured from it) and the coordinator's brief; O: the trace.
4. **Do they describe the world here?** Yes: the trace is of this task's own filing.
5. **The order.** The base first, then the second run, then the two whole-tree reads.
6. **The exits.** Green: the same trace after, below. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Yes, one filing from this tree on each build, measured 2026-12-23 (the coordinator's trace script around `make task-add`, load
   90 to 120): on develop's tools (2026-12-23T06:41Z) 505 s of clock and 435 CPU-seconds, every check run again, on this tree's build (2026-12-23T06:41Z) 28 s and
   30 CPU-seconds, each check once and clean. The largest left (observed 2026-12-23, method: that second trace): process-idents 8.3 CPU-seconds and its
   grep 3.4 (T26), the glossary's pass 4.4, gm-attributions 2.8. A second filing
   on that build cost 31 CPU-seconds and 60 s of clock (measured 2026-12-23 (the same script, T29's filing)). WITH THE FILING ONTO `staging`, which only
   the coordinator's tree makes and this tree cannot trace: 31 and the step's own 32.8 CPU-seconds of the coordinator's trace (checkout 29.5, its
   removal 2.2, the program 1.1), about 64 in place of 489 (observed 2026-12-23, method: the two traces added). That checkout is T29's.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: about 45 filings an hour at 489 CPU-seconds each is six of the machine's 22 cores.

**Found and left?**
- `check process-idents` is the largest check left, 8 to 10 CPU-seconds and its greps. Not fixed here: which of its judgments a change can leave
  out is a question of its own, and the base is wanted first. Filed as T26; lands before T07.
- The filing onto `staging` checks out the whole tree in a scratch worktree, 29.5 CPU-seconds and 2.2 to remove it (observed 2026-12-23, method: the
  coordinator's trace). Not fixed here: its judgments read files of that tree, so what a smaller checkout may leave out needs its own reading, and the base,
  which is most of the cost, is wanted first. Filed as T29; lands before T26.
- The close-out workflow and the verdict-apply agent run three of these checks with no base. Not fixed here: a workflow and an agent file, whose text
  has its own review. Filed as T27; lands before T26.

**Performance work?** yes - its answers are below.

**Decided by a measurement?** no - the fix removes work the trace names; no option was weighed on a figure, and no results file is saved.

### T09 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** `house-style-delta` 88.9, glossary 86.8, its and the other checks' git greps about 120, process-idents 17.6 and
   its two git logs 13.3, of 489 CPU-seconds.
2. **Removes work, or only moves it?** Removes it: a delta of the filing's own files, one run in place of two, one pass in place of one a term.
3. **What do you expect it to save, and why?** Most of the 489: each cause's own share above.
4. **How does the work grow with the settlement?** n/a (no map). With the tree: the delta no longer grows with every landing; the glossary's
   pass grows with the record's length alone, not with length times terms.
5. **What did the before and after show, and under what conditions?** Item 9 of the approach above: from 435 CPU-seconds to 30 (measured 2026-12-23 (one traced filing on each build, the host loaded in both)).
6. **Did any map move, and does it still keep the research?** None: tooling.
7. **What was decided, and where is it recorded?** Adopted; recorded in the head comments of `delta_base.rs`, `quick.rs`, `glossary.rs` and `owed.rs`.

<!-- plan-archive: archived 2026-12-23 -->
### T16 (502 T66's format round 1: `handed_in_passes`, on BUILDER_STOPS_READY_TO_LAND's card, changes the old rule with no ruling)

- **Approach**: the conversion wrote the code's pass for a handed-in task as a rule of the card. The old `decision.md` holds a builder of
  a started, open task the gate refuses and names no such pass, and none of 497 T03's task line, plan section, plan-review record and
  commit 7fb5f7c8ca gives a ruling, only a review's CLEAR. So the rule comes off the card and `not_ready_held` stands as decided. Its
  `why.md` paragraph says how the code tells an open task: a hand-in ticks its task in its own commit (486 T05), so one on record since
  the latest start is read as the tick where the session's tree stands behind it, the case 497 T03 mended. It says too where the
  code falls short: it passes a task its hand-in left open (`Leaves open:`, a build half). `history.md`'s 497 T03 entry is restated so,
  and an entry of this task's weighs the two readings. The two citations in `builder_stop_hooks.rs` and the `Asserts` line in its
  `tests.rs` name `not_ready_held`: comments alone, no behavior changed.
- **Cause**: the card was written from the code, not from the old decision. The verdict's other site of that cause, `cap_passes`, was
  mended on the card by the facts round; no task held its code fault, so T20 holds it with this one.

### T16 Approach (checklist part A)

1. **The goal, in the world.** The card states the hold as it was decided, and a reader learns from `why.md` where the code passes more.
2. **The constraints.** `old_rules_kept`, `why_no_ids` and `history_on_change` (`docs/process/process-format.md`); a light tree: documents and comments alone.
3. **Where each comes from.** O: `/diagram/.git/l7r-close-out/502-T66-format1.md`, its second `old_rules_kept` finding; O: `rust/gate/crates/land_hand_in/src/hand_in/own_tick.rs`, which hand-ins tick.
4. **Do they describe the world here?** Yes, read 2026-12-22: `own_tick.rs` ticks each task the message completes, none on a `Leaves open:` line and none of a build half; `handed_in` in the guard asks neither.
5. **The order.** Before the close-out's next format run. T20, the code's side, waits on nothing here.
6. **The exits.** Green: the first tier's checks and the next format run's `old_rules_kept`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `git grep handed_in_passes` finds no citation and no card rule, only this feature's records, and `check process-idents` is green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The card tells a reader that every handed-in task may stop unreviewed, which nobody ruled: the format finding.

**Found and left?**
- `docs/settings/process-citation-baseline.jsonl` still listed the guard's `ASK_LIMIT` and `WAIT_S` under paths the conversion had left, so `check process-idents` stood red on both rows (observed 2026-12-22, method: the check run in this tree): fixed here, both dropped by `--prune`.
- The guard passes more than was decided in two places: a task its hand-in left open, and under `background_held` any agent past the cap, not a builder alone. Visible effect: such an agent stops with its review unasked or its shell running. Not fixed here: a light tree compiles nothing. Filed as T20; lands before T14.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-23 -->
### T14 (the task line's finding: promotion's check stood on one compile place while an ordinary build held three it had borrowed)

- **Approach**: the critical path's two places, `token-0` and `token-1`, are lent to no ordinary build (`KEPT` in
  `rust/gate/crates/rustc/src/rustc/slot/policy.rs`, read by `Pool::grown` in `slot/pool.rs`, and the same in `_build_slot_grown`,
  `scripts/hooks/lib/build-slot.sh`). A critical build still grows by them. The policy's word `one` keeps back `token-0` alone, `all` neither.
  Chosen by a replay of 2026-12-21T11:00Z to 12-23T11:00Z, run 2026-12-23 (`docs/records/measurements/2026-12-23/511-t14-lent-places/results.md`).
- **Which of the task's two designs**: the second, an ordinary build borrows no more than two of the reserved places, its limit held over all
  ordinary builds together, since two builds at two each borrow all four.
  - Read as two a build, it moved the critical waits by -56 to +35 minutes a day, measured 2026-12-23 (`replay.py`).
  - The first, taking a place back as a compiler ends, is what 497 T91 already does (`token-want-more`), and it was live during the wait
    named. Cargo returns a byte only when no crate is ready, so there is nothing to take.
- **The cause**: a build that borrowed a place holds it until its cargo has no crate ready, and the pool lent every kept place, so
  nothing was left for a critical build that began later. The input was one `make decide`; the class is any ordinary build of many crates.
- **Every site with that cause**: a place is lent in two functions alone, `Pool::grown` (every `l7r-rust` cargo) and `_build_slot_grown`
  (every launcher's), observed 2026-12-23, method: `git grep` of `token-want-critical` and `grown`. Both are changed and tested.
- **The finding under this rule**: a critical build that begins beside any number of borrowers starts at once and grows to a second place at
  once, and a second critical build finds a place unless the first has grown onto both. No ordinary build can hold either. Past
  two, a critical build's growth still waits for the common and the lane's places, asked for ahead of every ordinary build (497 T91).
- **The price**: ordinary builds take 23 to 55% longer from asked to done on the busy day and 5 to 22% on the other, measured 2026-12-23 (`replay.py`).
  Keeping back one place costs them less and was declined: a critical build could still stand on it alone, the task's own finding.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the two places kept back | the words `one` and `all`; `rustc::tests::borrow` and `tests/hooks/test-l7r-gate.5.sh` section 22 | n/a, no map code | none | the word `places` |

### T14 Approach (checklist part A)

1. **The goal, in the world.** A promotion's build starts at once and has two compilers, whatever builders are compiling.
2. **The constraints.** Eight compilers at once stands; a holder's death frees its places; the shell and the Rust pool follow one rule.
3. **Where each comes from.** G: the count and the shared pool (the GM 2026-12-17, 2026-12-19, quoted in `slot/pool.rs`). O: the waits, by `waits.py`.
4. **Do they describe the world here?** Yes: promotion waited 10,284 s over 2026-12-22T11:00Z to 12-23T11:00Z, measured 2026-12-23 (`waits.py`).
5. **The order.** The replay, then the rule in both pools with its tests, then the audit entry.
6. **The exits.** Green: the first tier's checks and the shell suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: four rules replayed at three widths over two days, every row kept in `out.txt`.
8. **The budget.** One landing.
9. **Done, measured.** Here: a critical build takes its first place and grows to its second beside a build that has borrowed all it may, and two critical builds start there (the tests). Live: T60, a day after.
10. **Before moving a constant.** No count, reserve or share moves; `KEPT` is new, a GUESS label with its replay named.
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding: promotion compiled on one place while ordinary builds held every other.

**Found and left?** none

**Performance work?** yes: the checks' and the landings' waits; the answers are below.

**Decided by a measurement?** The critical path's two never lent, adopted; at most two a build, and one never lent, declined: `docs/process/audits/build-slot/part-6.md`,
"The critical path's two places are not lent (511 T14)", naming `docs/records/measurements/2026-12-23/511-t14-lent-places/results.md`.

### T14 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** Waiting for a compile place: 10,284 s of the 46,437 s promotion's builds took in a day, measured 2026-12-23 (`waits.py`).
2. **Removes work, or only moves it?** Moves it: the wait goes from the one build promotion stands on to the ordinary builds.
3. **What do you expect it to save, and why?** In the replay critical builds finish 130 to 282 minutes sooner in sum on the busy day and 13 to
   91 on the other, and ordinary builds take 1,293 to 2,566 longer on the busy day, measured 2026-12-23 (`replay.py`). No forecast: the replay's waits are not the observed ones.
4. **How does the work grow with the settlement?** n/a, no map code.
5. **What did the before and after show, and under what conditions?** Before: 10,284 s of waits, measured 2026-12-23 (`waits.py`). After: NOT MEASURED, T60.
6. **Did any map move, and does it still keep the research?** No map code.
7. **What was decided, and where is it recorded?** Adopted: the audit entry above.

