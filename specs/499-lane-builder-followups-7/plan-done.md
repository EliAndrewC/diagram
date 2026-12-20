# 499-lane-builder-followups-7 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-20 -->
### T09 (the sampler stepped 6 -> 5 three times on 2026-12-20 on process slots past 0.5 of pids.max while memory had room)

- **Approach**: measured, documents only (a light tree). Every sampler sample from 2026-12-15T01:32Z to 12-20T14:31Z (44,408,
  `mem-samples*.jsonl`, jq over `pids.current`, `held`, `pid_top`) and the sampler log's steps: the full load (6 to 8 trees held)
  peaks at 1,261 of 2,048, 99th 773 to 822; every pass of 1,024 is a `bash`/`git` burst gone in 20 to 40 s, measured 2026-12-20 (jq over the sampler samples); the largest rise
  between two samples is 548; `pids.events` max read 0 at 14:31Z, the container up since 12-17 13:15Z. Half is not right: the line
  answers bursts already over and costs a builder 10 minutes each, measured 2026-12-20 (jq over the sampler samples). The record sets `DOWN_FRAC` 0.7 (1,434 = one largest burst
  under the limit, no sample past it); `REFUSE_FRAC` 0.75 stays. Saved: `docs/records/measurements/2026-12-20/499-t09-pids-line/results.md`,
  named in `docs/process/audits/builder-count-auto.md`'s process-slots paragraph. The constant's change is code: filed as T11.

### T09 Approach (checklist part A)

1. **The goal, in the world.** The builder count steps down on process slots only when a fork could really fail, not on a burst
   of seconds.
2. **The constraints.** 463 T108's process-slot steps and handout refusal (`docs/process/audits/builder-count-auto.md`); the
   task line's "set the line where a fork would really fail, or explain why half is right".
3. **Where each comes from.** G: the task line. O: the sampler's samples and log, 2026-12-15 to 12-20.
4. **Do they describe the world here?** Yes: read from this container's own samples (jq over the five files) and its cgroup's
   `pids.max`, `pids.current`, `pids.events` at 14:31Z, measured 2026-12-20 (cat of the cgroup files).
5. **The order.** Before T11, which sets the constant this record names.
6. **The exits.** Green: the record saved and named by its audit entry. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The record's tables: peak 1,261, largest rise 548, line 0.7 (1,434) that no sample passed, measured 2026-12-20 (jq over the sampler samples).
10. **Before moving a constant.** `DOWN_FRAC` 0.5 GUESS (463 T108, "two builders' fan-outs of room"); this record replaces the
    guess with a measured line, moved by T11.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map change; the defect is the builder lost 10 minutes three times on 2026-12-20 for a burst already
    over, measured 2026-12-20 (the sampler log's steps 05:52:55Z, 10:47:00Z, 14:15:05Z).

**Found and left?**

- `DOWN_FRAC` at 0.5 steps a builder down for transient bursts (three times on 2026-12-20). Not fixed here: a code change, and a
  light tree compiles nothing. Filed as T11; lands before none.

**Performance work?** yes - a measurement of where the builders' loop loses builder-minutes (a `[perf]` measurement task).

**Decided by a measurement?** Adopted for T11 to build: `DOWN_FRAC` 0.7, `REFUSE_FRAC` 0.75 kept, recorded in
`docs/process/audits/builder-count-auto.md` naming `docs/records/measurements/2026-12-20/499-t09-pids-line/results.md`.

### T09 Filing checklist (in place of the plan review)

1. **Every figure the line names.** 3 step-downs on 2026-12-20 at 1080, 1025 and 1163 of 2048 processes, measured 2026-12-20 (the sampler log)
2. **The population and the share sampled.** every step line of make sampler-report since 2026-12-17
3. **What it must run before.** 6 -> 5 three times on 2026-12-20, line 0.5 of pids.max
4. **What is left and where filed.** The constant's change, filed as T11.

<!-- plan-archive: archived 2026-12-20 -->
### T10 (the GM 2026-12-20: "I want existing promotions and validations and builders to complete, but no new tasks to start" - at the weekly soft cap the runner briefed the run list on)

- **Approach**: the lane's runner pauses the pool itself at the weekly soft cap and, under that pause, briefs no run-list task while what runs finishes. A new module `rust/gate/crates/lane_dispatch/src/dispatch/run/soft_cap.rs`: `newest` reads the newest live reading under the soft cap's directory (`~/.claude/usage-cap`'s `latest-*.json` by modified time, the first naming an account whose week has not reset, each read by `l7r_base::soft_cap::reading`), and `at_cap`, asked by the handouts sweep (`dispatch/run.rs`'s `handouts`) every poll before the wind-down check, writes the soft cap's pause (`pool_hold::pause_as` with the `soft_cap` record `make pool-pause SOFT_CAP=1` writes, its reason that command's own text, now `l7r_gate_task::pool_hold::soft_cap_reason`) where a run list stands, no pause does and the reading is at its account's cap in force; one `soft-cap-pause` move and one INFO `owed` line say so, once a run list, account and cap. The pause lifts itself as 477 T401's does, once the cap is raised above the figure. `offer.rs`'s `free_walk`: under a pause carrying the soft cap's record, the RUNNER's walk goes on with every pick but a lane repair passed over (held back); the GM's own pause, and the session's offers under either pause, stop as before. Resumes (`run/resume.rs`) and the batch fix-ups (`dispatch/builder.rs`) never read the pause, and promotion and validation go on (a pause winds the lane down only beside a lane hold, `lane_hold::winding`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the pause at the cap, the repairs-only walk | n/a (lane tooling, no map) | n/a | none | n/a |

### T10 Approach (checklist part A)

1. **The goal, in the world.** At the weekly soft cap no new run-list task starts; builders at work, their resumes, the lane's repairs and fix-ups, promotion and validation run to their end; raising the cap lifts the pause.
2. **The constraints.** The task line; 477 T401's soft cap pause and its lift (`l7r_base::soft_cap`, `l7r_lane::pool_hold`); 477 T416's runner; POOL_TREES_KEPT_BUSY.runner_dispatches.
3. **Where each comes from.** G: the GM 2026-12-20 (request.md, the task line's quotation). O: the code read - `offer.rs`'s `free_walk` returned no pick at all under any pause, the lane's repairs included.
4. **Do they describe the world here?** Read in the tree: no lane crate read the usage figure; only `make pool-pause SOFT_CAP=1` wrote a soft cap's pause; a pause emptied the runner's whole walk.
5. **The order.** None: independent of the feature's other open tasks.
6. **The exits.** Green: `dispatch/run/soft_cap/tests.rs` (the newest live reading; at the cap the pause written once with its record and INFO line, not again after a resume at that cap, again at a new cap, lifted once the cap is raised, nothing with no run list, under the cap or with no cap directory), `dispatch/run/tests/resume.rs`'s `a_builder_stopped_under_the_soft_cap_s_pause_is_briefed_again_in_its_tree`, and the flow case `lane/src/flow/tests/soft_cap.rs` (a listed task not offered under the soft cap's pause, a repair still the runner's pick, the GM's pause holding both, the repair offered once lifted). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green under `make builder-checks` of `lane_dispatch`, `task` and `lane`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: at the soft cap the runner went on briefing run-list tasks, each headless builder spending the account's week past the cap the GM set; after the fix none starts there, and the repairs a red promotion owes still do.

Decisions (the task line did not dictate them):
- The pause is said by an INFO `owed` line, waking no one: it owes the session nothing, the coordinator's next wake sums it up, and a wake costs the capped account a session's turn.
- Once is keyed by run list, account and cap: a session's `make pool-resume` ends the run list too, so the runner pauses only where a list stands; a new list set at the cap (which lifts a pause) is paused again once, and a raised cap reached again pauses again.
- The runner's walk under the soft cap's pause holds back every non-repair pick (as a back-off does), so the ranking's repairs still reach a free tree; the GM's own pause (no soft cap record) stops the walk whole as before.
- The reading is any session's newest: the container is logged in to one account (a decision, unmeasured).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-20 -->
### T06 (check-3379, 49fee2e962, green, kept off develop e0f94303e9 on 2026-12-20: "the builder changed the section T89 Approach, which the clone removed")

- **Approach**: found on check-3379's commits by `git merge-tree --write-tree 49fee2e962 e0f94303e9` and the blobs it names (observed 2026-12-20, method: that merge-tree and `git cat-file blob`). The promotion's merge (`fast_track.rs`'s `promote`, no base given) has two merge bases (eb7eda6d3b, 807f5fd48f), so git's stage 1 is the VIRTUAL base, their own merge, which holds their conflict as lines: its `### T89 Approach` section ends in a `<<<<<<<<< Temporary merge branch 1` line, so `same_words` failed against green's copy (the same bytes at both real bases). `archived()` failed too: develop had not archived T89 but ROLLED it over into `plan/28-t87-to-t88.md`, a plan part, which the archive count (`archive/plan-done`, `plan-done.md`) never reads. The fix, `carry/sections/known.rs` (pure) and `fast_track/spec_files/known.rs` (git): before the section rule, and before `additions::both`, which read the same base, a conflicted plan's base is rebuilt section by section - a side's words where they equal a KNOWN copy (any real merge base's text of the file, or the copy in another plan file - roll-over part or archive part - of the side lacking the heading); git's where both sides' words are known and differ, or neither's is; git's base untouched where nothing moves. Not asked on a filing's lay, whose base is given. tasks.md conflicts in the same merge and did NOT settle: after the plan fix the real commits stopped on `an added line that is no list line: =======`, the same virtual base. Its union is now asked of each real base (the carry's 477 T147 rule, `carry/crossed.rs`), the answer of the bases that resolve taken where they agree: 807f5fd48f refuses (it lacks T90's box, which green holds as eb7eda6d3b did and develop edited), eb7eda6d3b resolves. Measured: a scratch test running `spec_files::merged` on 49fee2e962 and e0f94303e9 (deleted before the hand-in) wrote a tree with no conflict line in either file, T90's box develop's edited copy, plan.md develop's sections.

### T06 Approach (checklist part A)

1. **The goal, in the world.** A green snapshot reaches develop when nobody changed the plan section the merge stopped on.
2. **The constraints.** The section rule's own stops still stand where a side really changed a section (`carry/sections.rs`); a filing's lay keeps its given base (477 T235).
3. **Where each comes from.** O: check-3379's commits (observed 2026-12-20, method: `git merge-tree`); G: the task line.
4. **Do they describe the world here?** The red test `fast_track/tests/crossed.rs` reproduces the shape (the same commits merged twice, develop rolling sections into a part; observed 2026-12-20, method: `make rust-test ONLY=` on the old code) and stopped on old code with "the builder changed the section `### T9 (a)`, which the clone removed"; the real commits merge after the fix.
5. **The order.** None.
6. **The exits.** Green: the tests and the real commits' merge. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `fast_track/tests/crossed.rs` (plan and tasks.md), `carry/sections/known/tests.rs`, `fast_track/spec_files/known/tests.rs`; the scratch run on 49fee2e962 and e0f94303e9.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A green promotion was thrown away (42 minutes of checks, observed 2026-12-20, method: the task line's check-3379 record) and develop kept from moving; after it the promotion merges.

**Found and left?**
- develop e0f94303e9's 497 plan.md holds `### T88` and `### T88 Approach` and so does its part `plan/28-t87-to-t88.md` - one heading in two plan files, which the merge reproduces as develop has it (observed 2026-12-20, method: `git show` of both files at e0f94303e9). Not fixed here: a record's content, not this merge's rule. Filed as T12; lands before T07.
- A tasks.md union a real base refuses gives no answer: a base whose refusal and another's resolution differ only in a box the refusing base lacks is taken by the resolving one, as the plan reads a section unchanged at any one base. Fixed here.

**Performance work?** No.

**Decided by a measurement?** No.

