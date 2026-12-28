# S2256: what the reader said of each standing step, the hand-in

The `builder-step-check` agent's six replies of 2026-12-28, as given, in its own words; "my count" is the reader's. The rows of
`rust/gate/crates/checks/builder-steps.json` hold each verdict and its `later`. What was asked and what follows: `results.md`.

## builder-done: end: ADOPT

- **Later**: Only the builder's tree holds the uncommitted work and only its builder can answer a conflict there, so promotion has nothing to take until this has run. This is the total of the rows below, not a cost beside them.
- **Evidence**: hand_in.rs:1-60. reds.txt: 566.7 min, 1236 runs, 490 red over two days. cost-2026-12-26.txt: 479.5 min against 3542.7 stated. My count from the event log: 28.4 of the 566.7 min fall between `found` and `ready`, where the scratch set-aside and `kept_work::keep` run with no line or row.
- **Questions**: all hold for the whole; the repeated staging is failed at `part scratch`. Restate the minutes.
- **Reader**: `ac6576f2b848989c2`

## builder-done: found: ADOPT

- **Later**: It finds which pool tree the named tasks hold, and every later step acts on that tree. Promotion sees only commits on `staging`, so it cannot find a tree not yet handed in.
- **Evidence**: hand_in.rs:508-520; task_brief/src/builder_done/found.rs:133-169. reds.txt: 27.5 min, 1236 runs, mean 1.33 s. Its 0 red shows nothing: a refusal returns before the line is written.
- **Questions**: all hold; how often it refuses is not counted.
- **Reader**: `ac6576f2b848989c2`

## builder-done: ready: ADOPT

- **Later**: It refuses an unfinished merge, conflict markers, an empty tree or work with no green, while its builder still has the tree. Past it, ungreen work goes onto `staging` and turns a promotion red for the others in it.
- **Evidence**: hand_in.rs `handed` and `unready`; confirmed.rs `refused`, which confirms the kept green and tests nothing. reds.txt: 45 red of 1229 runs, 41 tasks, 23.9 min over two days. The log does not say which refusal each was.
- **Questions**: all hold
- **Reader**: `ac6576f2b848989c2`

## builder-done: base: ADOPT

- **Later**: The work must be laid on `staging`'s tip as it is at that moment, and the swap compares against it. It is one ref read with no fetch, so nothing is saved by moving it.
- **Evidence**: hand_in/based.rs; hand_in/staged.rs `base`. reds.txt: 0.2 min over 1102 runs, mean 0.01 s.
- **Questions**: all hold
- **Reader**: `ac6576f2b848989c2`

## builder-done: resume: ADOPT

- **Later**: A conflict resolved by hand stands only in the builder's tree. Without this the next run would lay the work afresh and ask for the same resolution again; promotion never sees a stopped hand-in.
- **Evidence**: hand_in.rs `resume` and `resumed`. reds.txt: 431 runs, 69 red in 28 tasks, 16.0 min over two days. cost-2026-12-26.txt: 14.0 min against 7.5 stated.
- **Questions**: all hold; restate the minutes.
- **Reader**: `ac6576f2b848989c2`

## builder-done: apply: ADOPT

- **Later**: Conflicts with other hand-ins are common, and the builder who knows the work resolves them here. Left to promotion, each would stop a batch and need a repair by someone who did not write the work.
- **Evidence**: reds.txt: 197 red of 928 runs, 124 tasks, 73.0 min over two days. builder-pool.log, my count: 160 `hand-in-conflict` lines on 2026-12-26 and 45 on the 27th.
- **Questions**: all hold for joining the work to the tip; two of its parts are refused below.
- **Reader**: `ac6576f2b848989c2`

## builder-done: part sweep: REFUSE

- **Later**: It can go with nothing put in its place: `.gitignore` names `*.profraw`, so the hand-in's staging never takes a new one. Lost: stray ignored files stay on disk, for a disk sweep and not a builder's wait.
- **Evidence**: .gitignore:84, confirmed by `git check-ignore` for the root and `rust/`; task_brief/src/builder_done.rs:449-461 lists ignored files too; hand_in/staging.rs stages from `git status`. reds.txt: 6.6 min over 928 runs in two days.
- **Questions**: catches/seen: the stated fault, a profile file committed, is already prevented, and I found no case since the ignore line. later: nothing is left for a later stage to find.
- **Reader**: `ac6576f2b848989c2`, acted on by S2275

## builder-done: part scratch: REFUSE

- **Later**: Promotion cannot do it, but the hand-in's first step already commits the same work to a ref. Use that commit, and make a new one only where commits were folded back or a resume resolved more. Lost: nothing if those two cases stay.
- **Evidence**: hand_in/kept_work.rs `keep` commits the whole tree on HEAD with `f.message()`; hand_in.rs `scratched` then stages all and commits the same content, parent and message on a plain run. reds.txt: 13.3 min over 928 runs. The saving is not measured: the tree's own index must still be brought to the work.
- **Questions**: done again: FAILS, the same content is staged and committed twice in one run. catches: FAILS, "work lost by a stopped hand-in" is now held by `kept_work`.
- **Reader**: `ac6576f2b848989c2`, acted on by S2275

## builder-done: part detach: ADOPT

- **Later**: It writes the scratch ref and base file that a stopped hand-in is resumed from, in the builder's own tree. No later stage could write them, and it costs almost nothing.
- **Evidence**: hand_in.rs `placed`. reds.txt: 0.8 min over 928 applies and 0.2 min over 122 carries.
- **Questions**: all hold. The row's `does` is out of date: the tree is moved to the tip in `pick` (`apply_onto`), not here.
- **Reader**: `ac6576f2b848989c2`

## builder-done: part pick: ADOPT

- **Later**: This is the join of the work with `staging`'s tip, where a conflict shows while the builder can still resolve it. At promotion the same conflict would stop a batch of other builders' work.
- **Evidence**: hand_in.rs `placed`; `apply_onto` joins in git's store and does one checkout where the join is clean. reds.txt: 45.5 min over 928 applies and 4.4 min over 122 carries. Its lines are always code 0; its conflicts show as `apply`'s 197 reds.
- **Questions**: all hold
- **Reader**: `ac6576f2b848989c2`

## builder-done: settle: ADOPT

- **Later**: It is the last look at the joined files before the commit. History is never rewritten, so a marker committed here stays and reaches every tree cut from `staging`; the scan at `make static` and the push comes after that.
- **Evidence**: hand_in/committed.rs `unmarked`. docs/process/CONFLICT_MARKERS_NEVER_STAGED/why.md: twice in two days, once across 23 files, about an hour to redo. reds.txt: 14.6 min over 1281 runs. Its 259 reds are mostly conflicts reported from `apply` and `resume`, not markers caught.
- **Questions**: all hold. `ready` scans too, but before the join, so the content differs. `generate`, `page` and `render` last logged on 2026-12-22; drop them from `logged`.
- **Reader**: `ac6576f2b848989c2`

## builder-done: lane-start: ADOPT

- **Later**: A runner's supervisor ends when no work waits, and the next hand-in is what starts it again. Without this the work could sit on `staging` until some other filing or tick came.
- **Evidence**: lane_runner/src/runner.rs:791-840, which starts validation's and promotion's runners; docs/process/DEAD_RUNNER_RESTARTS_ITSELF/CLAUDE.md `restarted_with_work_waiting`. reds.txt: 0.5 min over 609 runs, mean 0.05 s.
- **Questions**: all hold; how often it found no runner is not counted.
- **Reader**: `ac6576f2b848989c2`

## builder-done: direct: REFUSE

- **Later**: Promotion's runner already tries a promoted `[blocking]` task on `main` by itself. Lost: a fix in `tests/` or `scripts/` alone would wait for its promotion; `make develop-fix` serves where promotion is stopped.
- **Evidence**: hand_in/committed.rs `landed_direct` runs `scripts/land-tooling.sh` with the builder waiting, not just a log line as the row says. Event log, my count: one `direct` line since hand-in lines began on 2026-11-29, on 2026-12-02, code 1 (did not land). docs/process/EXPEDITE_BYPASSES_FULL_GATE/CLAUDE.md gives promotion's route; lane.jsonl shows it tried five times from 2026-12-26T17:44Z to 12-27T18:53Z.
- **Questions**: seen: FAILS, one use in four weeks and it did not land. later: FAILS, promotion does it. minutes_day: FAILS, the row's 0 hides a landing run the builder would wait on. The GM's ruling of 2026-11-29 keeps a direct route for `[blocking]` tasks (that ident's history.md), so check that promotion's route satisfies it before this one is removed.
- **Reader**: `ac6576f2b848989c2`, acted on by S2275

## builder-done: waits and builds: REFUSE

- **Later**: Already gone: a hand-in confirms the builder's green and builds nothing, and promotion builds the checks fresh. Lost: a list written by an older build is found at promotion. Mark the row `out` so it cannot come back unasked.
- **Evidence**: 6436d23e56; hand_in/own_check.rs:1-8, quoting the GM, 2026-12-23: "we *never* recompile or retest our tooling unless there's a strong reason. And certainly not at builder hand-in". Event log, my count: `slot-wait` 944.7 min and `tool-build` 640.1 min on 2026-12-23, no line of either after that day; cost-2026-12-26.txt and cost-2026-12-27.txt show 0 runs.
- **Questions**: later: FAILS, promotion does it. done again: FAILS, it rebuilt what `make builder-checks` had answered. minutes_day: FAILS, 1471.4 stated against 0 now. returned: FAILS if it came back, as the GM's words are against it.
- **Reader**: `ac6576f2b848989c2`

## builder-done: first-pass: ADOPT

- **Later**: It only holds the asks, and its cost is theirs. It runs in the builder's tree before the commit; promotion sees the work once the builder is gone and the tree freed. This adopts the place, not any ask in it.
- **Evidence**: hand_in.rs `pass()`. Phase lines (my count): 574 runs, 26.7 min, 62 red on the 26th; 147 runs, 6.5 min, 12 red on the 27th. The stated 401.7 is from before 516 T01. It also runs two asks with no row among these 13: `procedure::unanswered` and `record_refusal`.
- **Questions**: all hold for the pass itself; each ask is ruled below
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: ask wording: REFUSE

- **Later**: The hand-in's own tick makes the same call on the same changed paths seconds later, before anything is committed. Lost: the refusal comes one step later, and a task the tick skips (build half, left open) is not asked until its own tick.
- **Evidence**: hand_in/wording.rs and task_tick/src/tick/refusal.rs:601 both call `wording::hand_in_refusal`. The file's reason, that only the lane's tick would refuse, is out of date: own_tick.rs ticks in the hand-in. It fires often (59 refusals in kept transcripts, my count), mostly for an unjudged process rule, which that same call also returns.
- **Questions**: done again FAILS (same function, same content, same run)
- **Reader**: `aad5ff0aedb6bcd6e`, acted on by S2276

## builder-done: ask process_exits: ADOPT

- **Later**: Only the author knows whether a changed refusal changed its rule, and one line or entry says so. At promotion a session would have to re-read each such change to write it. Unasked, the decision and the code drift apart unseen.
- **Evidence**: 21 refusals over which rule changed, in kept transcripts dated 12-22 to 12-27; 55 of 723 develop commits since 12-26 carry `Rule unchanged:` (my counts). The GM raised it: DECISION_RECORDED_WHERE_MADE/history.md, 483 T19. The row's "starts no program" is wrong: it reads git diffs. Its time is inside first-pass.
- **Questions**: all hold. Its second half (`finished_owed`, 13 refusals in two days) is told earlier by builder-checks (foretold.rs) but refused only here.
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: ask completes: REFUSE

- **Later**: The promotion's review can read the messages once and reopen a task ticked with work unbuilt; no other builder is broken by it. Lost: a wrong tick stands until then. If kept at all, ask measurements only, not every message saying "filed as".
- **Evidence**: completes.rs names two incidents (464 T69: two tasks; 477 T217: one, its rest already filed). Of 68 refusals in kept transcripts from 12-18, I matched 53 to a commit answering `Completes:`, 2 to `Leaves open:`, 13 to neither. The 14 I read were all the "filed as" form.
- **Questions**: seen FAILS (two incidents, and most refusals stopped finished work); later FAILS; narrower FAILS
- **Reader**: `aad5ff0aedb6bcd6e`, acted on by S2276

## builder-done: ask review_again: REFUSE

- **Later**: Promotion runs the checks that ejected the change again on its repair, and a session filing the repair can ask for a new review there. Lost: a repair under an unchanged plan section may land on its old verdict.
- **Evidence**: 0 refusals found in the kept transcripts, whose dated first-pass refusals start 12-18, against 96 ejections since 12-18, 94 with a repair (lane.jsonl; my counts). The tick already checks that the hand-in is the ejection's own repair (refusal.rs `ejected_refusal`).
- **Questions**: seen FAILS (no case found); later FAILS (breaks nobody else, and no cost of mending it later is shown)
- **Reader**: `aad5ff0aedb6bcd6e`, acted on by S2276

## builder-done: ask decisions: REFUSE

- **Later**: The batched review that reads the list can ask for a missing one, once a batch. Lost nothing today: review-tier is `builder`, where this ask returns at once. Weigh it again if the knob moves.
- **Evidence**: decisions.rs `refusal` returns none at tier `builder`; `make tiers` shows `builder` since 2026-12-09. 0 refusals found in kept transcripts (my count). decisions.rs `commit` is a separate function and stays.
- **Questions**: seen FAILS; later FAILS
- **Reader**: `aad5ff0aedb6bcd6e`, acted on by S2276

## builder-done: tick: ADOPT

- **Later**: Work and tick are one commit, so staging never holds work whose task reads open. A tick at promotion was weighed and rejected: a second writer of the task's state. Its refusals are answers only the builder can give.
- **Evidence**: TASK_TICK_BRANCH why.md `tick_in_hand_in`, and history.md (promotion's tick rejected). Phase lines (my count): 603 runs, 94.4 min, 78 red on the 26th; 159 runs, 18.0 min, 11 red on the 27th. The cost file's 166.5 adds the parts to the whole.
- **Questions**: all hold, once the wording ask before it goes. At a median 6.9 s it is the dearest step here; restate the 72.7.
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: part stage: ADOPT

- **Later**: The commit is made from the index, and the first pass and record writes change the tree after the first staging. Nothing later can add a file the builder's commit left out.
- **Evidence**: committed.rs `made`; staging.rs adds only the paths `git status` names. Phase lines (my count): 5.2 min over 603 runs on the 26th, 1.2 over 159 on the 27th; stated 51.5.
- **Questions**: all hold
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: part index: ADOPT

- **Later**: It saves the staged index just before the tick, so a refused tick's writes can be put back in the builder's tree. That is needed within the same run.
- **Evidence**: own_tick.rs `in_commit` runs `git write-tree`, then `read-tree --reset` on a refusal; 89 ticks were refused in the two days (reds.txt). 2.9 min on the 26th, 0.4 on the 27th. The row is wrong: it writes no archive index. Correct `does` and `catches`.
- **Questions**: all hold on what the code does, not on the row's words
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: commit: ADOPT

- **Later**: This is the hand-in itself: promotion takes commits from staging, so there is nothing to promote until it is made.
- **Evidence**: decisions.rs `commit`; formatted.rs skips the format hook on a carried commit already formatted. Phase lines (my count): 11.6 min over 539 runs on the 26th, 1.8 over 153 on the 27th, none red; stated 52.6.
- **Questions**: all hold
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: swap: ADOPT

- **Later**: It puts the commit on staging, where promotion reads it. The compare-and-swap keeps one hand-in from overwriting another, and no hand-in waits in line for it.
- **Evidence**: staged.rs `moved`. 760 runs, 4.4 min in two days (reds.txt); 198 red, which are lost swaps, not faults (my count: 174 of 569 runs lost at least one).
- **Questions**: all hold
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: carry: ADOPT

- **Later**: It runs only after a lost swap, when staging has moved. Without it the builder starts the hand-in over, and a conflict is best resolved by the one who wrote the work.
- **Evidence**: staged.rs `carried`; past_filing.rs takes a shorter way for filings. The hand-in's own carries (my count): 155, 4.4 min on the 26th; 43, 1.2 min on the 27th; 7 red. The other 1,056 `carry` lines are source `overlap`, so reds.txt's 39.8 min overstates it.
- **Questions**: all hold
- **Reader**: `aad5ff0aedb6bcd6e`

## builder-done: keep: ADOPT

- **Later**: It writes the done line and refs the lane reads and frees the tree for the next task. Left to promotion, every tree would stay held until then.
- **Evidence**: builder_done.rs `kept_in`; committed.rs `kept`. Phase lines (my count): 31.3 min over 436 runs on the 26th, 6.1 over 126 on the 27th, none red; stated 177.7. The release is 21.7 of the 37.4 min (reds.txt).
- **Questions**: all hold. The notices it gathers (copied, others, unreviewed, unclosed, claims) refuse nothing and were not weighed one by one.
- **Reader**: `aad5ff0aedb6bcd6e`
