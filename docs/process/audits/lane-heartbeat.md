---
kind: adopted
title: the coordinator's heartbeat - origin/main unmoved past an hour while the lane has work wakes the session
for: a lane stall no runner writes a line for wakes the coordinator anyway - make lane-wait writes one owed line each ceiling the stall lasts, and the pool-idle Stop rule holds the session's Stop over it where no wait runs (464 T160, T158's part 3)
measured: unmeasured
first-audit: the lane's log over a week of develop-to-main landings - each heartbeat line's stall, and whether what it named was a real stall (nothing landing for a reason the session had to act on) or a healthy lane caught mid-attempt
measurement: none yet of the knob. Derived from the lane's own times: honest attempts ran 0.3 to 28.5 minutes (wake::STALL_S's reading of 2026-11-28) and fix-ups arrived 8 to 50 minutes after their brief (median 15; stuck.rs's reading of 2026-12-01), so a healthy lane moves origin/main well inside an hour; lane-43 left it unmoved about 12 hours (12:26Z 2026-11-30 to 00:56Z 2026-12-01) and the session, woken only by lines, heard nothing
command: make rust-test CRATE=rust/guard ONLY="heartbeat pool_idle_hooks"; make rust-test CRATE=rust/gate/crates/lane_watch ONLY="wake"
falsifier: a heartbeat line over a lane that landed within the next ten minutes with no act of the session's, more than twice in a week (raise the knob); or a stall past two hours with no heartbeat line (the line's reading of main or of the lane's work is wrong)
threshold: either, once in a week of develop-to-main landings (GUESS)
cost: at each poll of make lane-wait, two git spawns (origin/main's tip and its newest reflog entry); past the ceiling, a rev-list and one ancestry check a waiting hand-in; the same once a coordinator's Stop
last-audited: never
cadence-days: 30
covers: HEARTBEAT_S
---

464 T160 (`rust/guard/shared/lane/src/lane_wake/heartbeat.rs`, read by `rust/gate/crates/lane_watch/src/wake.rs` and
`rust/guard/builders/src/guards/pool_idle_hooks.rs`). HEARTBEAT_S (`LANE_HEARTBEAT_S`) = 60 minutes, a GUESS: the period of the hourly cron
the coordinating session ran as a stopgap, which this replaces. When main moved is the later of `refs/remotes/origin/main`'s newest
reflog entry and its tip's committer time; the lane has work where develop is ahead of origin/main, a batch is open or a hand-in
waits that origin/main does not contain by ancestry. Said once a ceiling (keyed by main's tip and the ceiling's count), never once a
poll. Labeled easier routes: an unfetched clone reads a main moved elsewhere as unmoved, and a hand-in cherry-picked onto main by the
direct route while its done ref stands reads as waiting - each a wake too many, never one missed.
