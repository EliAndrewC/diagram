# Tasks - feature 461, the landing lane

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `plan.md` (CLEAR at round 3: D1-D15 and its phases 0 to 5), `spec.md` (US1-US5, FR-001 to FR-010), `data-model.md`,
`contracts/lane-cli.md`, `quickstart.md`, `research.md` (R1-R3).

Every task is tooling, so every task is `research: rendering`. Each task is one plan phase item, sized for one builder (at most three
jobs, `scripts/container/builder-brief.md`), and leaves the session a working route when it lands (plan, "The phases - each usable
on its own"). Each line names its files, its D-numbers, its Verify (the plan's) and its order. A task whose files include a HELD
file (`rust/guard/src/**` but its tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit
FILE=<file> WHY="<reason>"` for each before the first edit. Each new refusal's test is written first and seen red, then the check
deleted and the test seen red again (constitution XVIII). New code owes 100% line coverage from its own tests (plan, X). American
spellings, hyphens only.

**Ready now** (nothing blocks them): T01, T03, T04, T05. T02 is ready once T01 lands. Every other phase-1 task waits on T05, the
baseline taken before the first code edit (plan, XIII).

**The 451 parts this feature takes over** (spec, "Taken over from feature 451"), each carried by the task named: T302 part 1 (T03
confirms it), T302 part 4 (T30), T307 part 2 (T06), T307 part 3 (T14), T307 part 1 and the T307 box (T27), T308 (T16), T405 (T28),
T415 (T26). Not taken over but answered: 451 T525, its removal replaced by D1, carried by T30. Their 451 boxes were closed at the move
of 2026-11-27 (feature 462, FR-003), each pointing to the task here that carries it; T302's parts 2 and 3 moved to feature 462 as
`451 T302`.

## Occasions

- none: tooling only - the gate's land, task, tree and new lane crates, the guard's shared queue and its gate-write, pool-idle,
  stall-watchdog and clone-sync guards, the Makefile and `scripts/`; no map feature, sheet, glyph, placement rule or research page
  changes.

## Dependencies

Phase 0 (T01-T04) changes nothing for the session. Phase 1 (T05-T10) is the hand-in: T05 first, then T06 and T07 side by side, T08
after both, T09 after T07, T10 after T08. Phase 2 (T11-T23) is the lane: T11, then T12 and T13, T14 after both, then T15-T22 as each
line says, T23 the phase's real batch last. Phase 3 (T24-T26) after T23. Phase 4 (T27-T30) after phase 3 is in use. Phase 5 (T31)
over the first like window after phase 3 is the route.

## Implementation strategy

Land phase by phase: each phase is a working route on its own (constitution XV), so a blocked phase stops none before it. Phase 1
alone already moves the night's refusals before a gate onto the builder with the context; phase 2 takes integration out of the
coordinator (US1, US3); phase 3 the whole red path (US4, US5); phase 4 makes the lane the one route; phase 5 measures it.

## Tasks

### Phase 0 - the record (no engine code; plan, "The phases")

### Phase 1 - the hand-in (US2, FR-002; D3, D4, D14)

### Phase 2 - the lane (US3, FR-003, FR-005; D1, D2, D5, D6 steps 1, 2 and 4, D7, D8, D9, D13, D14)

### Phase 3 - the whole red path (US4, US5, FR-004; D5, D6 steps 3 and 5, D7, D14)

### Phase 4 - the one route (FR-001, FR-008; D10, D11)

### Phase 5 - the after-measurement (FR-006, FR-007, FR-010; D12, D13)

- [ ] T91 462 T549's ejected done commit (1136054db4, lane repair r1, why unplaced, 2026-11-28T02:54Z) carries the '#! order=queue' rule FR-011 overrules - a queue's order jumping 462's own performance work in builder_queue next, set_down_hooks next_performance_where and task_start perf_first; its repair is still offered to free builders as READY work (461 T81's reader ranks it as 462 share work). Withdraw r1's rule or rebuild it as T81's within-feature step 5 only; 462's queue.txt header line is then a comment (rust/guard/shared/src/builder_queue/policy.rs); lands before T82
      research: rendering
- [ ] T99 the lane's landed line reports the minutes since the last resume, not the batch's: 462-4 'landed' minutes 0.1 against 12.9 run minutes over 5 runs and 91.7 wall (461-2: 0.0 against 4.3; 462-2: 0.4 against 2.0) - FR-005's status line and D12's figures read it; rust/gate/crates/lane (the landed event's minutes summed over the batch's run lines, kept across a resume); observed 2026-11-28, method: dev/measurements/2026-11-28/461-t23-lane-first-batches/t23-batches.py over lane.jsonl
      research: rendering
- [ ] T92 make verify's review commit (l7r-gate own-split, rust/gate/crates/task/src/own_split.rs, 461 T36) keeps no put-back rule: a clone file the bundle edited and reverted while another task's change remains is taken whole into the review commit, so the reviewer sees the other task's change (land-alone's Python dropped it by reading each Edit's strings from the transcripts, 451 T202). No case met it: the last 8 review commits held 0-27 files, none since pool trees (2026-11-25); port leaves_change only if a verify bundle meets one
      research: rendering
- [ ] T112 tests/hooks/test-set-down-hooks.sh section 14's 'a prompt while it waited' case is timing-bound (a 0.5 s sleep against L7R_IDLE_CHECK_SECS=2) and failed 1 of 3 runs at load 23-32 on 22 cores, observed 2026-11-28 in T104's tree (rc=2, the block said where silence was owed); 46 of 46 on the other two
      research: rendering
- [ ] T105 policy::Source::Repair(String) ranks a feature's lane repairs by their ids as text, so r10 is handed out before r2 though filed after it (rust/guard/shared/src/builder_queue/policy.rs Source, the module's step 5 says repairs first within a feature, in no order; observed 2026-11-28 reading the derived Ord): rank a repair by its filing order (its number) instead
      research: rendering
- [ ] T106 Prose still says make builder-next and make builder-done's next dispatch name the READY entry 'performance work first' (451's rule) and the unlisted performance tasks first, where 461 T82 made them the scheduling policy's pick (dev/builder-policy.txt, FR-011): rust/gate/CLAUDE.md's task row (builder_queue.rs), scripts/container/builder-brief.md (THE QUEUE IS A FILE bullet), docs/guards.md's pool-idle row (no SCHED_OK), docs/process-decisions.md line 524; restate each, naming the policy, SCHED_OK and make builder-brief's departure refusal
      research: rendering
- [ ] T119 T104 (set-down Stop hook and make task-start onto the policy) must land before T83: SC-007's replay needs every handout path; the T82 plan section says only that T104 lands after T82 (specs/461-landing-lane/plan.md, tasks.md ordering)
      research: rendering
- [ ] T154 a standing lane hold (461 T152) is named to the model only inside a Stop block: at a passing Stop pool-idle prints it (Answer::Print, plain stdout), which Claude Code shows in the transcript and may not put in the model's context - unverified 2026-11-28; name it at the prompt too, where clone-sync already prints the lane's unread lines as a Notice (rust/guard/src/guards/clone_sync_hooks.rs near its lane_wake::take_unread call; rust/guard/src/guards/pool_idle_hooks.rs judge_hold), or measure that a Stop hook's stdout reaches the model
      research: rendering
- [ ] T158 [bugfix] a guard's printed line at a prompt drops every other guard's Notice of the same prompt: protocol::run (rust/guard/shared/src/protocol.rs) returns the printed text before it builds additionalContext, so on a prompt where clone-sync prints (a sync line, the lane's unread lines, and since 461 T152 a standing lane hold's line at EVERY prompt) or escalation prints its owed note (461 T143), scratch-sweep's disk note (rust/guard/src/guards/scratch_sweep_hooks.rs, its one Answer::Notice at UserPromptSubmit) is lost unsaid; found by T143's builder, made constant under a hold by T152 - say both (the notices after the printed lines, as a Stop's block now carries its printed lines), with a protocol test
      research: rendering
- [ ] T191 gate-write: make targets that write a tracked record outside specs/ or only on a flag still pass into a gated tree - download-add (research/to-download.md), budget-change (dev/work-budget-changes.jsonl), feature-report WRITE=1 (specs/<f>/report.md): each measured seen 2026-11-29 by preflight --tree-check --would-write (exit 1); rust/guard/src/guards/gate_write_hooks.rs MAKE_WRITE holds by target name alone, so feature-report needs its WRITE= read (a plain run is a read) - left by 461 T80
      research: rendering
- [ ] T192 [bugfix] the correctness tier's start (rust/gate/crates/lane/src/runner/check.rs start, asked by make lane-start and make lane-release right after the lane's start) spawns through the same lane-tree launcher with no lock and no build knob, so under a hand landing's hold of the lane's tree - where 461 T115 now spawns the lane's runner unbuilt - the check tier's spawn still builds a stale l7r-gate outside the lock in the tree the hand landing runs in; found by T115
      research: rendering
- [ ] T193 an integrate repair's done supersedes the refs of the changes its handout left in the rest file (461 T102) whether or not the builder applied them: builder-done asks nothing of <tree git dir>/l7r-rest, so a builder who resolves the first conflict and skips the rest hands in a commit that drops those changes and deletes their done refs; refuse the hand-in while the rest file stands and a listed change's non-spec files are not in the tree (rust/gate/crates/task/src/builder_done.rs, builder_done/rest.rs; found by 461 T102, 2026-11-29)
      research: rendering
- [ ] T194 [bugfix] a batch fix-up's hand-in cannot answer a review-gate declaration (found by T168, read from the code 2026-11-29): its first pass asks review-gate.sh over the fix-up's delta before the commit exists, and rust/gate/crates/reviews/src/reviews/owed/declared.rs commit_occasions reads only base..HEAD's messages, so an Occasion: line in MSG is never seen and a fix-up edit of drawing or placement code (CODE paths, redrawn::placed) is refused with nothing to answer but reverting it; read the pending MSG's Occasion lines at hand-in (as the commit will carry them) or name that in the refusal
      research: rendering
- [ ] T196 make task-time's T512 table gives a task of another feature landed in a develop-to-main batch 0 lines and no tokens: over 2026-11-29T08:46Z-16:46Z 13 of its 41 rows (464-develop-to-main-tier 462:T581, 461:T163, 461:T189, 462:T564 ...) read +0 -0 and 0.0k though their commits stand on main (da71703768 '462 T581:', 9ab7cc7921 '461 T163:', a4d531f51b '461 T189:'), so FR-007's task size and the per-task tokens miss them, and the row files them under 464's directory; read a row's own feature from its <f>:T<n> (rust/gate/crates/measure task_time); observed 2026-11-29, method: dev/measurements/2026-11-29/461-t31-after/task-time-0846-1646.txt beside git log --grep
      research: rendering
- [ ] T198 T31's comparison is over a window D12's likeness test calls NOT LIKE: 2026-11-29T08:46Z-16:46Z held 1.51 builder trees (the night 3.19, band 0.5; median load 12.1 against 14.1, inside its band), with 2.03 h of no builder tree at all (12:08Z-14:10Z) and the pool at four places; no 8 h window after the switch passes, so either rerun dev/measurements/2026-11-29/461-t31-after/ (after-figures.py like, after-tokens.py, after-lane.py) over the first LIKE window, or the GM restates the band (trees held within 0.5 of the night's, a GUESS knob) for a pool that now runs two to four builders; observed 2026-11-29, method: output-like.txt and output-pieces.txt there
      research: rendering
- [ ] T199 [bugfix] the lane runner's test stand-in PHASE (rust/gate/crates/lane/src/runner/run/tests.rs) has no trailing newline, so a phase-<task> file written on a later attempt of the same batch is glued onto the earlier line of l7r-events/<spec>.jsonl and never read: a test asserting a later run's red (a halving's sets, the rest after an ejection) reads it green unless the file adds its own \n (found by 461 T165: fixup.rs's mixed red read its second run red only in the gap; T165's tests add the newline themselves). End PHASE with \n and drop the per-test + \n (tests/fixup.rs lint test, T165's halved.rs), re-reading each test that writes a phase file across several attempts
      research: rendering
- [ ] T200 [bugfix] the scheduling policy's pick can be a task whose own brief the sizing rule refuses: 461 T162 stood first 14:16Z-16:23Z on 2026-11-29 while make builder-brief refused it as too large a measurement for one brief, and every brief in that span (22 of them, plus 3 refused or repeated) passed it on SCHED_OK - the ranking (l7r_shared::builder_queue::policy, gather/unlisted_of) names a command the brief refuses; measured by 461 T83 (dev/measurements/2026-11-29/461-t83-us6/results.md, output-part2-escapes.txt)
      research: rendering
- [ ] T201 a departure's refusal names no queue line for a pick that waits: 461 T157 (edits ~/.claude/settings.json, the GM's to approve) stood first 08:59Z-12:05Z on 2026-11-29 and was passed on SCHED_OK 22 times with the same ground, where one make queue-add F=461 T=T157 WAITS=GM line quiets it for every later brief; the refusal (rust/gate/crates/task/src/builder_brief.rs, departure) offers only SCHED_OK - name the WAITS line beside it, or after a pick's second escape on one ground; measured by 461 T83 (dev/measurements/2026-11-29/461-t83-us6/results.md)
      research: rendering
- [ ] T202 T83 part 2 rerun over the first LIKE window: its count (2026-11-29 08:46Z-17:21Z: 42 of 59 free trees given to work ranked below the pick, 41 on SCHED_OK, 1 with none - 464 fix-up r34 at 09:12:37Z, where the live brief found no departure and the replay of today's reader does, the one disagreement of 59) is over a window D12 calls NOT LIKE (1.51 builder trees held against the night's 3.19); rerun replay.py, analyze.py and escapes.py of dev/measurements/2026-11-29/461-t83-us6/ over the first like window (as T198 does for T31), and trace r34's disagreement
      research: rendering
- [ ] T203 coordinator-hooks still does not see git pull, reset, revert, clean, a whole-tree checkout or a patch on stdin in the clone, and reads stash pop|apply as a write of the whole clone (a stash of tasks.md alone is refused): count them in the main session's transcript since T148 landed (dev/measurements/2026-11-29/461-t92-t148/git-writes.py's replay) and build them only if one wrote a held file (rust/guard/shared/src/tree/written.rs, rust/guard/src/guards/coordinator_hooks.rs; found by T148) Also (the round arbiter's ask:lane-24-fixup, 2026-11-29): a same-call `git diff ... > p; git apply p` of a free file is held as a write of the clone (git-writes.tsv 04:44:24Z); escape COORDINATOR_EDIT_OK; make it pass while 17:03:53Z's held-file shape stays refused, both pinned in coordinator_hooks' test.
      research: rendering
- [ ] T207 [perf] [benefit: 10 min/day, GUESS on its line's 24.6% of compiler-process looks unslotted (dev/measurements/2026-11-29/461-t162-builds/results.md)] the tool-profile builds take no build slot and write no Phase line: scripts/gates/l7r-gate.sh (l7r-gate, l7r-rust) and scripts/hooks/l7r-guard.sh (l7r-guard) run cargo build --profile tool in each tree's own target after the tree moves or a rust/gate|rust/guard edit - 24.6% of compiler-process looks in a 34-min live census (2026-11-29 19:59Z-20:33Z, up to 10 rustc and 1.49 GiB at once unslotted, 20 episodes in 3 trees, 6 of them after a handout), and on 2026-11-28 03:59Z four handouts in 17 s put at least 24 rustc past one cargo's 22 beside a lone pre-warm at 8.43 GiB; price holding a slot (or the small lane) for them and booking a Phase line, a detached guard build keeping its hook limit (dev/measurements/2026-11-29/461-t162-builds/results.md)
      research: rendering
- [ ] T209 the sampler's top names no pid or command line, so a large process cannot be told apart or followed for growth: an l7r-gate of 1.231-1.235 GiB was the largest outside the builds 2026-11-29 16:01:49Z-16:11:20Z and no record says which (the tier runner's own process was 7-11 MiB through a 34-min census, a measure task-time 721 MiB) - add top_pid and top_args to the sample in rust/gate/crates/measure/src/measure/sampler.rs (dev/measurements/2026-11-29/461-t162-builds/results.md)
      research: rendering
- [ ] T213 [perf] [benefit: 20 min/day, GUESS on its line's 43.8% of compiler looks a tree's own builds (dev/measurements/2026-11-29/461-t207-tool-slots/results.md)] a pool tree whose rust/gate, rust/guard and workspace files equal develop's runs the shared tools' build (scripts/hooks/lib/tool-source.sh) instead of building its own: a tree's own l7r-gate.sh builds were 43.8% of compiler looks (869 of 1,986), one build up to 11 rustc and 2.54 GiB, 2-4 trees at once in 110 of 416 looks, 2026-11-29 22:54Z-23:08Z, after 464 T62 (dev/measurements/2026-11-29/461-t207-tool-slots/results.md); price the tree-hash compare a make pays against the builds saved
      research: rendering
- [ ] T220 [perf] [benefit: 30 min/day, GUESS on its line's lane stalls of 30-60 min each passed over for sub-minute cuts on 2026-11-29/30] the scheduling policy ranks performance tasks by their expected benefit, not by class and feature share (the GM 2026-11-30: 'you are appropriately prioritizing these efficiency / performance tasks according to how important they are, i.e. how much benefit they are expected to grant?'): each [perf] task line carries an estimate - minutes a day of wall clock or blocking it saves, or session turns, with its source (a measured figure or GUESS) - and builder_queue::policy ranks [perf] by it, an unestimated task after the estimated; on 2026-11-29/30 four builder slots went to claims-walk passes and two to task-time instruction cuts (each under a minute a run) while lane stalls that cost 30-60 min each (464 T82, T59) waited; make task-add for a [perf] task asks for the estimate
      research: rendering
- [ ] T221 [bugfix] tests/hooks/test-l7r-gate.1.sh is red on develop: the launcher's shared-tools redirect (461 T213 tools_same, T215 print-fresh, scripts/hooks/lib/tool-source.sh) reaches the suite's fixtures through the real ~/.cache/l7r-tools - 'no binary, L7R_GATE_NO_BUILD -> refused (expected rc=1, got rc=0)', 'print-fresh: ...by its path (/home/agent/.cache/l7r-tools/good.<sha>/l7r-gate) (expected rc=0, got rc=1)', 'a stale binary whose build failed is not named' (log .git/l7r-hooks-failed/20261130T032004*-l7r-gate.sh.1-*.log); every batch gate's full hooks-test is red with it. Fix: the suite (and the launcher's other suites) run with L7R_TOOLS_DIR on a scratch dir, or the redirect is off unless the tools' on-file names the clone the call runs in
      research: rendering
- [ ] T222 [bugfix] set_down_hooks::performance's PERF_TAG (rust/guard/shared/src/guards/set_down_hooks.rs) reads [perf] only among the bracketed tags right after the id, so 462's moved tasks written '- [ ] T509 (451 T509) [perf] ...' and T22 are no performance work to the scheduling policy (found by 461 T220 on 2026-11-29: 2 of 9 open [perf]-tagged 462 boxes, neither with a Performance checklist heading); let a leading '(<feature> T<n>)' stand before the tags
      research: rendering
- [ ] T223 [bugfix] set_down_hooks::performance's PERF_TAG (rust/guard/shared/src/guards/set_down_hooks.rs) reads [perf] only among the bracketed tags right after the id, so 462's moved tasks written '- [ ] T509 (451 T509) [perf] ...' and T22 are no performance work to the scheduling policy (found by 461 T220 on 2026-11-29: 2 of 9 open [perf]-tagged 462 boxes, neither with a Performance checklist heading); let a leading '(<feature> T<n>)' stand before the tags
      research: rendering
- [ ] T224 [bugfix] a promise ruled FILE (escalation-check MODE PROMISE, make promise-ruled RULING=FILE) names a task but does not rank it: the promise stands unenforced until the task is picked, which the scheduling policy may leave for days (2026-11-30: 'restart with make lane-stop NOW=1, never kill' ruled FILE against 464 T89, built within the hour only because the session picked it). make promise-ruled RULING=FILE marks the named task [bugfix] (or files it so) so the policy's bugfix class takes it before ordinary work; the GM 2026-11-30: 'do we have something already in our process reviewer about a new hook to stop you from promising to do something better in the future instead of just making a tooling fix'
      research: rendering
- [ ] T225 [perf] [benefit: 20 turns/day, GUESS from tonight's count of single-fix builders] the scheduling policy bundles small related tasks into one builder (the GM 2026-11-30: 'it sounds like you're saying that we're... what, filing a separate task for each issue found? As opposed to a single builder tasked with "do everything necessary to reconcile these issues and land everything"? ... if we find lint errors and then also a runner bug, then I'd expect those to all be fixed in the same task regardless'): make builder-next / the pool-idle Stop name a bundle (make builder-brief T=T<a>,T<b>,T<c>, up to the brief's 3 jobs) when up to three READY tasks share a crate or a suite and each is small (a task line naming one file or one constant, or a doc restatement), so a builder's spin-up - brief, tree, pre-warm, a check run of 1-5 min, the session's turns - is paid once; on 2026-11-30 464 T91, T93, T96, T100 were four builders for small lane/guard fixes
      research: rendering
- [ ] T226 lane-31's tier review f51 (461 T220): the one PERF_TAG defect was filed twice, as 461 T222 and T223, the same [bugfix] line word for word with two template plan sections; withdraw T223 (make task-withdraw), keep T222
      research: rendering
- [ ] T227 [bugfix] lane-31's tier review f52 (461 T220): make task-add's benefit() files a [perf] title that already carries a malformed field ('[benefit: 30 min, GUESS]', '[benefit: 30 min/day]') without running value() on it, so the task silently reads as unestimated and ranks last; read the title's field with value() and refuse with its error unless it is UNKNOWN; pin the case in rust/gate/crates/task/src/task_add/tests/benefit.rs
      research: rendering
