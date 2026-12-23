# How we work, and why: the process decisions with their reasoning and numbers - part 7 of 11

Part 7 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02) (continued)

### 2026-11-26

- `docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-11-26/builder-brief-replay/` - 451 T334's replay of briefs. **Adopted**: make
  builder-brief and its guard.
- `docs/records/measurements/2026-11-26/cargo-hashes/` - 451 T301 part 1: a crate's 20 to 31 hashes are live build configurations, nothing
  rebuilt needlessly. **No decision** in part 1 (the task stayed open; its later parts are in 451's and 462's plan-done records).
- `docs/records/measurements/2026-11-26/carry-replay/` - 451 T300 part 1: 24 of 30 conflicting carries pass where 16 did. **Adopted**: make
  carry's by-section merge of plan.md and request.md.
- `docs/records/measurements/2026-11-26/edit-hook/` - 451 T373: an Edit's hooks, about 10 minutes a day. **Left for more data**: six levers
  filed (451 T383-T388), each decided in its own task.
- `docs/records/measurements/2026-11-26/feature-unify/` - 451 T325: one feature set per library, 58 rustc runs for 58 targets where 75 ran.
  **Adopted** (the manifests and `guard_deps/feature_sets.rs`).
- `docs/records/measurements/2026-11-26/file-overlap/` - the m15 file-overlap measurement, kept with 451 T298-T301's filing. **No decision**
  recorded against this file beyond its being kept; `rust/gate/crates/land_carry/src/carry/overlap.rs` cites it.
- `docs/records/measurements/2026-11-26/tmp-clutter/` - 451 T365: TempDir::new lists the whole temp directory (5.3 s against 2.1 s).
  **Left for more data**: ten levers and findings filed; the tempdir change later built cites it (`rust/guard/shared/base/src/tempdir.rs`).

### 2026-11-27

- `2026-11-27/461-t03-land-alone-callers` (deleted) - 461 T03: only a session's own clone lands alone, confirmed by reading.
  **No decision**: a confirmation (closing 451 T302 part 1).
- `docs/records/measurements/2026-11-27/461-t10-phase1/` - 461 T10: the lane's phase 1 on real work (27 hand-ins, 0 of 7 landings refused
  before a gate against 17 of 39). **Adopted** (phase 1 kept); 461 T59 and T60 filed.
- `docs/records/measurements/2026-11-27/agent-hook/` - 451 T388: an Agent call's hooks, 153 to 344 ms PreToolUse. **Left for more data**:
  451 T491-T494 filed.
- `docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-11-27/builder-brief-clone/` - 451 T353/T360. **Adopted**: the builder-brief
  guard holds a hand-written STOP POINT brief to the marker; a brief with no STOP POINT line still passes, measured and stated.
- `2026-11-27/carry-heads` (deleted) - 451 T419/T404. **Adopted**: make carry merges plan.md by heading line; both stopped
  carries of 2026-11-27 replay through.
- `docs/records/measurements/2026-11-27/checks-start/` - 451 T364/T341. **Adopted**: a test run ends at its program's exit; the code-views
  cache survives the launcher's touch (first build 7.5 s to 0.3 s); 451 T434 filed.
- `docs/records/measurements/2026-11-27/clone-sync-name/` - 451 T384: 630.6 to 94.9 ms median. **Adopted**; lever F (diff-index before
  status) **declined**, as it changes verdicts.
- `2026-11-27/clone-sync-sessions` (deleted) - 451 T386: a clean Edit's reads 12,728 to 1,818. **Adopted**.
- `2026-11-27/guard-detached-build` (deleted) - 451 T452: a guard build past its limit finishes detached (the next call
  uses it 10 of 10 times). **Adopted**.
- `docs/records/measurements/2026-11-27/hook-floor/` - 451 T439: the staleness walk as one find -newer, 4.1 ms a call less. **Adopted**; a
  kept stamp **declined** (it could miss an edit made through Bash, a fast-forward or another session); 451 T456 filed.
- `docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/hung-test-runs/` - 451 T445: the four long test runs were pre-warm tests,
  already bounded.
  **Left for more data**: 451 T454 and T455 filed.
- `docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/land-test-time/` - 451 T455: the land crate's 61 to 102 s green runs not reproduced in 70 runs.
  **Left for more data**: catching one alive filed as 451 T463.
- `docs/records/measurements/2026-11-27/landing-named-files/` - 451 T294: replayed over 486 landings, refuses exactly T270's. **Adopted**;
  a modify-only carry filed as 451 T447.
- `docs/records/measurements/2026-11-27/message-delivery/` - 451 T297's second half: 14 mid-work messages all delivered. **No decision**: it
  found nothing to change; `scripts/container/builder-brief.md` states the delivery as measured.
- `docs/process/PLAN_READ_BY_SECTION/measurements/2026-11-27/plan-reads/` - 451 T499: 3.68 MB of plan text in builders' tool results.
  **Adopted**, as the case for make plan-section (451 T501; `rust/gate/crates/plan/src/plan/show.rs` cites it).
- `2026-11-27/pool-follow-ups` (deleted) - 451 T296's four pool follow-ups. **Declined**, all four: a cache seed (260.1 s cold
  against 187.9 s seeded, for one cold tree in 35 h), a hold command and a range carry (covered by that night's tooling), the message
  re-render (left to 451 T338).
- `docs/process/POOL_TREE_PREWARMED/measurements/2026-11-27/prewarm-keys/` - 451 T367/T411: a first test build told wide 28 of 29 times
  before. **Adopted**: the pre-warm keeps the small lane's key and runs the lint passes (17.3 s nobody waits on).
- `docs/records/measurements/2026-11-27/slot-waits/` - 451 T420: no real wide wait reached 5 s; 87.4 s of small-lane waiting with a wide slot
  free. **Left for more data**: 451 T425 and T426 filed.
- `docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/2026-11-27/t387-hold-writes/` - 451 T387: the check state saved only where a call
  changed it (0 of 22 writes where 22). **Adopted**; 451 T488-T490 filed.
- `docs/process/AGENT_WAVE_THROUGH_WORKFLOW/measurements/2026-11-27/t488-wave-marks/` and
  `docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/2026-11-27/t489-dead-hold/` - 451 T488/T489: a dead hold purged (95.4 to 7.8 ms), a
  wave's marks applied once. **Adopted**; 451 T496 filed.
- `docs/records/measurements/2026-11-27/t490-part-read/` - 451 T490: the hot hooks read the check state in part (37 to 18 ms). **Adopted**;
  451 T505 and T506 filed.
- `docs/process/AGENT_WAVE_THROUGH_WORKFLOW/measurements/2026-11-27/t505-wave-wait/` - 451 T505/T506: a check-wave row waits at most 6 h (a
  GUESS knob). **Adopted**; the looser scan **declined** (it saves about 1 ms, not 5 to 8); 451 T507 filed.
- `docs/records/measurements/2026-11-27/t507-part-cost/` - 451 T507: the Bash prefilters' whole-state read is 54% of a hot hook's gap.
  **Left for more data**, then built as 451 T508 (the next line).
- `docs/records/measurements/2026-11-27/t508-prefilter-stream/` - 451 T508: both Bash prefilters stream the state (7.3 to 3.4 ms). **Adopted**;
  451 T509 filed.
- `docs/process/DISK_SWEPT_BY_AGE/measurements/2026-11-27/t515-prune/` - 451 T515: the cache sweep prunes inside live build directories
  (about 83 GB of 246.8 GB). **Adopted**; 451 T517 filed, T518 priced.
- `docs/records/measurements/2026-11-27/t520-cache-working-set/` - 451 T520 (T518 inside): the per-tree working set priced. A shared
  third-party cache **declined** (sccache hit 0 across target directories); the rest as 451 T520's plan-done section records.
- `2026-11-27/t533-scratchpad-take` (deleted) - 462 T533: a one-off take of landed scratch (14.61 GB). **No decision**: a
  one-off clean-up; 462 T550 filed.
- `docs/records/measurements/2026-11-27/t536-record-readers/` - 451 T536: who reads 451's large records whole, the before figure. **Adopted**,
  as the case for the records' split (`rust/guard/shared/records/src/features/archive.rs` and `rust/gate/crates/plan/src/plan/once.rs` cite it).
- `docs/records/measurements/2026-11-27/test-selection/` - 451 T342: a test selection would save 14 to 32 builder-minutes in 11.6 h. **Left for
  more data** then (three hung runs cost more than it saves; 451 T435 filed), later **adopted** as 451 T435's `make rust-test ONLY=`
  (`rust/gate/crates/rustc/src/rustc/only.rs`).
- `docs/records/measurements/2026-11-27/two-tier-trial/` - the two-tier trial's landings and task-time record (451 T308, T410). The decision
  is "Two tiers of checking" above; this is its trial data.

### 2026-11-28

- `docs/records/measurements/2026-11-28/461-t126-three-branches/` - 461 T126's measurements for the three branches. **Adopted**: the plan's
  D16 to D25 (`specs/461-landing-lane/archive/plan-done/010-T126-T126.md`), built as 461 T130-T142.
- `docs/records/measurements/2026-11-28/461-t23-lane-first-batches/` - 461 T23: the lane's first 8 batches. **Adopted** as recorded: D1 stands,
  D9 no limit to 27.4 min, D11 the clone's target kept; 461 T99-T101 filed.
- `2026-11-28/long-task-minutes` (deleted) - where nine long tasks' minutes went, six ranked changes. **No decision** recorded
  against this file: which of its six changes were taken is not tied to it in the record (its change 5 names 462 T586 as building it).
- `docs/records/measurements/2026-11-28/small-task-floor/` - the floor of a small task, six ranked cuts. Cuts 3 and 5 **adopted** (cited by
  `rust/gate/crates/land_run/src/phase.rs`, `rust/gate/crates/checks/src/checks/file_scale.rs`, `rust/gate/crates/rustc/src/rustc/fmtfile.rs`);
  the other cuts' decisions are not recorded against this file (cut 4, the advisor call, it names as the GM's word).
- `docs/records/measurements/2026-11-28/t562-io-contention/` - 462 T562: IO contention, the levers priced. **Left for more data**: git fsync in
  test fixtures filed as 462 T563.
- `docs/records/measurements/2026-11-28/t563-fsync-tmpfs/` - 462 T563: tests' git without fsync, trialled against a tmpfs TMPDIR.
  **Adopted** (core.fsync=none in every Rust test runner); the tmpfs filed as 462 T565.
- `2026-11-28/t565-tmpfs-wrap` (deleted) - 462 T565: the tests' TMPDIR on a tmpfs in a user and mount namespace. **Adopted**.
- `2026-11-28/t567-lane-drop-flake` (deleted) - 462 T567: the lane-drop test failed at load behind a forked child's copy of
  the lock's descriptor. **Adopted**: the lock let go by flock -u.
- `docs/records/measurements/2026-11-28/t568-hooks-fsync/` - 462 T568: the hook suites' git without fsync. **Adopted** (hookrun.sh appends
  core.fsync=none) though four suites timed off and on showed no gain the sample can show; the record gives no further reason.
- `docs/records/measurements/2026-11-28/t573-guard-wait/` - 462 T573: a hook's call beside a good guard binary no longer waits for its build
  (L7R_GUARD_STALE_SECS, a GUESS knob). **Adopted**.
- `docs/process/COVERAGE_FLOOR_FULL/measurements/2026-11-28/t575-load-flakes/` - 462 T575: a closing test browser waited for under a
  minute's ceiling (2 of 8 red runs before, 0 of 16 after); four guard tests wait on the sweep's lock. **Adopted**.
- `docs/records/measurements/2026-11-28/t579-lint-placement/` - 462 T579: lint's placement and the shared compile. **Declined** for now
  ("build neither now"); the landing tier's lint, the lint's text and its slot waits filed (462 T580-T582).
- `2026-11-28/t584-cover-step` (deleted) - 462 T584: a red coverage run names its failing step. **Adopted**.

### 2026-11-29

- `2026-11-29/461-closeout` (deleted) and `2026-11-29/464-closeout` (deleted) - close-out records of boxes whose work
  stands on develop or main (461 T91, T99, T105, T106, T112, T119, T154, T158, T98 and T118 withdrawn; 464 T18, T23, T26, T34, T39,
  T47, T49). **No decision**: evidence for ticks.
- `docs/records/measurements/2026-11-29/461-t162-builds/` - 461 T162: the builds the slots do not bound traced. **Left for more data**:
  461 T207-T209 filed.
- `2026-11-29/461-t177` (deleted) - 461 T177: none of four fix-forwards stands on develop. **No decision**: a check.
- `docs/records/measurements/2026-11-29/461-t207-tool-slots/` - 461 T207: the tool-profile builds take a wide build slot. **Adopted**.
- `docs/records/measurements/2026-11-29/461-t83-us6/` - 461 T83: US6 (SC-007) measured NOT LIKE (1.51 trees). **Left for more data**: 461
  T200-T202 filed.
- `docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/2026-11-29/461-t92-t148/` - 461 T92 and T148, the two conditional tasks read: T92 NOT ARISEN, T148 ARISEN.
  **No decision** beside those readings (T148's follow-up in its own record).
- `docs/records/measurements/2026-11-29/rust-analyzer-off/` - 461 T157: the session's rust-analyzer plugin off (3.0 GiB RssAnon).
  **Adopted**, on the GM's word (2026-11-29): *"yes please turn it off"*; the change is outside the repository.
- `docs/records/measurements/2026-11-29/t582-lint-slot-waits/` - 462 T582: the builders' lint slot waits (21, 6.6 min), all from
  BUILDER_LINT=1. The all-passes-in-the-lane lever **declined** (its memory premise unmeasured); 462 T613 filed.

### 2026-11-30

- `docs/records/measurements/2026-11-30/461-t198-like-scan/` - 461 T198/T202: no 8 h window after the switch is LIKE the night (106 scanned).
  **No decision**: the load band fails; r34's disagreement traced to 461 T114.
- `docs/records/measurements/2026-11-30/461-t203/` - 461 T203/T191: coordinator-hooks reads a same-call diff and apply by the diff's files;
  gate-write holds three targets while a gate runs. **Adopted**.
- `docs/records/measurements/2026-11-30/461-t214-tools-share/` - 461 T214: T213's after census (own-launcher looks 61.9%, 71 misses; io full
  10.7% at five builders, past T159's 5% stop). **Left for more data**: 461 T216-T218 follow it.
- `docs/records/measurements/2026-11-30/461-t242-net-load/` - 461 T242: D12's load band restated net of the gates. **Left for more data**:
  T198 and T202 not rerun, carried to 461 T243.

### 2026-12-01 and 2026-12-02

- `docs/records/measurements/2026-12-01/462-t607-coverage/` - 462 T607: the 10 crates' coverage reds all reached by 464 T41-T43, T155.
  **No decision**: nothing left to close.
- `docs/records/measurements/2026-12-01/468-t01-t04-check-first/`, `docs/records/measurements/2026-12-01/470-t01-t03-check-first/` and
  `docs/records/measurements/2026-12-01/470-t04-t05-check-first/` - check-first records: 468 T01 done by 461 T30 and others, T04's first half
  built; 470 T01, T03, T04, T05 overtaken by 451 T285 (and 464 T62, builder-done's commit). **No decision**: the tasks were done
  elsewhere.
- `docs/records/measurements/2026-12-01/468-t15-clippy-fix/` - 468 T15: clippy --fix mends 2 of 14 batch lint errors. **Declined**: the
  lane step not built.
- `docs/records/measurements/2026-12-01/469-t05-stray-land-run.md` - 469 T05: the stray land test run was a builder by hand. **No decision**:
  a cause found, no runner outside the leak pin.
- `docs/records/measurements/2026-12-01/470-t10-brief-sizing-week/` - 470 T10: 906 briefs. **Declined**, both open sizing rules: no JOBS
  refusal on a measurement, no numbered form in EDITS.
- `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-01/472-t01-close/` - 472 T01: the close of 451 measured. CONTEXT_CAP_TOKENS **kept** at 300k (flat
  per-call speed); the rest as its record states (SC-001, SC-002 met; the D14 knob table missing).
- `docs/records/measurements/2026-12-01/472-t05-plan-reads/` - 472 T05: a builder's plan bytes after make plan-section down 89%. **Adopted**
  (make plan-section stands); levers filed as 472 T22-T24.
- `docs/records/measurements/2026-12-01/472-t06-hand-on/` - 472 T06: keeping the prefilter's bytes costs 1.5 to 2.7 ms a no-hold call against
  0.45 to 0.83 ms saved. **Declined**: not built.
- `docs/records/measurements/2026-12-01/472-t07-cover-binary-hits/` - 472 T07: T574's cover-binary key, 0 of 102 crate runs stood in. **No
  decision** recorded against this file.
- `docs/records/measurements/2026-12-01/472-t20-callgrind-task-time/` - 472 T20: 472 T10's callgrind saving not measurable through make.
  **Left for more data**: the target filed as 472 T21 (the next date's line).
- `docs/records/measurements/2026-12-02/callgrind-472-t10-task-time/` - 472 T21's make callgrind, 472 T10's saving measured (2.69 G of
  53.15 G instructions). **Adopted** (the target); the saving a record of 472 T10's change.
- `docs/records/measurements/2026-12-01/473-t08-hooks-tmpfs/` - 473 T08: each hooks suite's TMPDIR on its own tmpfs (a full run peaks at
  193 MB of shared memory). **Adopted**.
- `docs/records/measurements/2026-12-01/t02-link-heal/` - 472 T02: the gate test build's link heal on a broken cache healed (73 s). **Adopted**
  as it stands; the narrower drop **declined** (it healed 1 of 7 in 58.5 s, not taken on two tries).
- `docs/records/measurements/2026-12-01/t04-tmpdir/` - 469 T04: the four guard tests pass under a scratchpad TMPDIR (743/743). **No
  decision**: not reproduced.
- `docs/records/measurements/2026-12-02/463-t135-d4-cold-trees/` - 463 T135: step 7's eleven trees, their expected cold builds (the tool
  and guard builds 6 min a pool tree, check 13, land 12) and disk (16 GB a pool tree, about 133 GB in all against 193 free). **Adopted**
  as migration.md's D4 lines; review's and pages' lines are a GUESS (no cache standing).
- `docs/records/measurements/2026-12-02/463-t136-step7-warm/` - 463 T136: step 7's eleven trees made and warmed in turn, the two builds
  4.1 to 6.9 min a tree (57.0 min in all) and 1,752 MB a tree (19.3 GB in all), no tree left cold by the disk floor. **Adopted**
  as migration.md's measured lines under D4's expected ones: the trees stand warm for step 8's cutover; D4's minutes held, its
  disk lines are a grown cache's, not a warmed one's.
- `docs/records/measurements/2026-12-02/470-t21-page-session-tree/` - 470 T21: a page session needs nothing in a pool tree a builder lacks
  but one `make record` (5.9 s cold); its marker reaches no reader (a top-level `claude -p`, no `agent_id`); a replay of 201 page
  sessions found 0 of 4,790 writes a confinement would catch and 1,575 `/tmp` writes it would refuse. **Left for the session**: the
  confinement as 470 T79 (build or withdraw); the page sessions' scratch moved off named `/tmp` paths **filed** as 470 T80.
