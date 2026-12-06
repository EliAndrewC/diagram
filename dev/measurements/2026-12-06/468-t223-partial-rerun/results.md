# 468 T223: the partial re-run (land-tier-checks fixup-partial) with T222 in the runner

Measured 2026-12-06, 02:40-03:10Z, by 468 T223's builder. Follows 468 T205
(`dev/measurements/2026-12-05/468-t205-partial-rerun/results.md`). The table is `reruns.txt` beside this file.

## Verdict: 4 of the 6 batches asked for - the guard-suite half saves, the crate-check half keeps nothing

Since T205's reading, four fix-up batches ran with T222 in the runner's build (lane-218 to lane-221). The fifth, lane-222, still
had its fix-up running at 02:45Z. That is short of the task line's 6, so the rest is filed as T252.

What the four show:

- **Guard suites: the reach rule exercised in all four, no red.** Every fix-up answered a tier review's red as well as its
  others. A review red has no class-table row, so the class table kept nothing, and the reach rule alone decided what to keep. It
  kept 36, 61, 47 and 66 guard suites (of 74) and ran 0, 9, 25 and 4 shards, which add up to 0, 52, 299 and 31 suite-seconds. The
  same suites took 1,270, 2,049, 2,472 and 1,259 suite-seconds at the batch's red attempt. That is the load the keep took off the
  machine. The next batch's first gate ran every suite green after each one, and every landing run was green and pushed: the hooks
  stamp that made lane-216's push refuse (r259, c93861f36a) held.
- **Crate checks: 0 kept in every batch.** Fix-ups touched rust/guard/shared in three of four batches, and rust cover then re-ran
  over 34 crates. Where lane-218's fix-up touched only rust/gate/crates/task, cover ran over 5 crates and 30 stood "unchanged". The
  rust-checks reach test (`Kept::reads_any`) reads the same `key_inputs` as the stamp key. So a crate the fix-up does not reach
  already stands unchanged on its stamp before the keep is asked. The `reach` scope can keep a crate check only where its key
  moved for a reason outside the commit, such as a compiler or a base that moved. This is not a defect, because nothing is run
  twice or wrongly kept. It does mean the crate-check saving T203 hoped for comes from the stamps, not from the reach rule.
- **Re-run minutes: 4.1, 6.1, 9.8, 6.3 (median 6.2).** T205's baseline was a median 3.7 min for the 15 lint fix-ups re-run at
  `full` on 2026-12-05, but the two sets are not like for like. In these four, rust cover (156, 243, 419, 231 s) was the longest
  step, run side by side with hooks-test. At the red attempt, the longest single shard of the suites that were later kept took
  140, 519, 530 and 211 s. **GUESS** (that shard's time was taken under the red attempt's load): if the suites had not been kept,
  hooks-test would have been the re-run's longest step in lane-219 (~4.6 min more) and lane-220 (~1.9 min more), and not in
  lane-218 or lane-221. That is roughly 1.6 min a re-run on average over the four, an estimate, not a measurement.

## What each batch shows

- **lane-217** (runner fb59ba506d, without T222): not a sample. It answered a lint red only, and its re-run was its landing run
  (9.6 min).
- **lane-218**: the review's reds only (f268 scope, f269/f270 prose). Its fix-up 442d4882c1 changed rust/gate/crates/task and
  some docs. Hooks: 36 suites kept, 38 unchanged, 0 run. Cover ran over the 5 crates the task crate reaches, and 30 stood unchanged.
  4.1 min.
- **lane-219**: its first red was lane lint. Later the guard/shared lint, 4 cover-runs and review f277's scope red were added to
  the same fix-up. Fix-up 4fcbeaf152 changed the lane, rustc, guard and guard/shared crates. Hooks: 61 kept, 9 shards run (52 s),
  4 unchanged. Cover ran over 34 crates (242.8 s). 6.1 min, against 16.1 min for the red attempt.
- **lane-220**: its first red was lane lint, and task and guard lint, 5 cover-runs and 3 review reds were added later. Fix-up
  e45e240d44 touched the lane, rustc, task, guard and guard/shared crates. Hooks: 47 kept, 25 shards run (299 s). Cover over 34
  crates took 418.6 s. 9.8 min.
- **lane-221**: its first reds were three lints, and a cover-run, f283 scope and f284 redo were added later. Fix-up 0049df0507
  touched the lane, rustc, task and guard/shared crates. Hooks: 66 kept, 4 shards run (31 s). Cover over 34 crates took 231.3 s.
  6.3 min, and its landing run took 3.0 min.

## Levers priced

- **T251** (build): a measure subcommand, `measure fixup-reruns`. The task line asked for it, but this measurement's stop point
  changes no source, so it is filed instead. Its spec is the method below.
- **T252** (measure again): T223's rest, the 2 or more batches after lane-221. It also asks whether hooks-test or rust cover is
  the longest step of the re-run once more batches are in.
- **T253** (price a rule): a class-table row for a tier review's reds. Every batch here answered one, and its lack of a class
  emptied `keeps()`. A row keeping the crate checks for a review red would leave the lint and cover-run rows to decide. In
  lane-219 to lane-221 those rows keep cover in every crate whose own files the fix-up did not touch, about 4 or 5 crates run in
  place of 34. GUESS: ~2 min a re-run. The risk is a GM call, because a prose or scope fix can still change Rust code.

## Method (commands, units)

- Batches: the `fixup`, `fixed`, `beside`, `run`, `landed` and `start` lines of `/diagram/.git/l7r-lane/lane.jsonl` from
  2026-12-05T21:00Z, and the `owed` lines' `appended` units (the reds amended into the one fix-up's repair entry, which T222's
  `answered` reads).
- Runner builds: the `start` lines' `built`, then `git merge-base --is-ancestor 40713d3ab9 <built>` (T203) and `02cb921198
  <built>` (T222). Every build from 1efbf2cbc8 (22:00:45Z) on holds both.
- Knob: `make tiers` showed `land-tier-checks fixup-partial since 2026-12-05T18:48:33Z`, unchanged over the window.
- Logs: the red attempt `attempts/<batch>.beside-1.log` and the fix-up re-run `attempts/<batch>.beside-<n>.fixup-<sha>.log`.
  T224 now gives the re-run its own file. Counts are `grep -c` of `hooks-test: <suite> kept across fix-up`, of `rust-checks: <check>
  kept across`, `unchanged on` and `(on|report) <crate>` per check, and the `hooks-test: N guard suites green, M unchanged` line.
  Suite-seconds are the sum of the `hooks-test: ran` line's shard seconds, and the longest is its first entry. Kept suites were
  priced at the red attempt by mapping each kept suite to its shards there (`<suite>.<n>`), using a one-off reader not kept here
  (T251 builds it). `rust-checks: cover build of ...` and `cover tests and reports ...` give cover's parts, and `== static: rust
  cover == green <s>` gives its whole.
- Minutes: the `beside` line whose `head` is the `fixed` commit (the re-run), the red attempt's `beside` line, and the `run` line
  that landed.
- Why rust-checks keeps nothing: `rust/gate/crates/rustc/src/rustc/across.rs` (`stands`, the `reach` arm calling
  `Kept::reads_any`) against `kept.rs` (`reads_any` reading `key_inputs`, the stamp key's own inputs). The marks were present:
  `/diagram/.git/worktrees/land/rust-checks/cover-*.attempts` list lane-218-1 to lane-222-1. So the keep did not fail for want of a
  mark. Each crate check stood "unchanged" first, or was reached.
