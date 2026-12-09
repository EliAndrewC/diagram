---
kind: adopted
title: a landing's cohort group sent TERM again until empty, 10 ms apart, then KILL after a hundred tries
for: a cohort member that swallowed one TERM between its fork and its exec is still ended with the cohort, and a member that ignores TERM cannot outlive the landing
measured: 2026-12-08
first-audit: 477 T241's loop of 477 T239's test, 400 runs 40 at once under a loaded machine
measurement: old code (one TERM after the wait) 45 of 400 runs left the member running (477 T241, load 26-31 on 22 CPUs), 34 of 400 again on 2026-12-09 (477 T263, load 35-40); TERM until empty 0 of 400
command: make rust-test CRATE=rust/gate/crates/land ONLY="land::long_runs"
falsifier: a landing whose stop took GROUP_TRIES tries, then KILL, on a member that handles TERM, or a member of a stopped cohort found running after the landing ended
threshold: 1 such member (GUESS)
cost: at most GROUP_TRIES group signals and 1 s of pauses at a cohort's stop, and at a stopped landing's for each held group (477 T266); one signal where the group is already empty
last-audited: 2026-12-09
cadence-days: 30
covers: GROUP_TRIES
covers: GROUP_PAUSE
---
A landing stops its cohort (`rust/gate/crates/land/src/land/long_runs.rs`, `stop_cohort`, 477 T239) by a TERM to the cohort's
process group, waits on the leader, and sends the group TERM again where the first was sent. One TERM there could land on a
member still between its fork and its exec, the shell's trap still its handler, and be swallowed (check-2048's red, repair r413).
`end_group` (477 T241, restored by 477 T263 after the eject 026e6863aa) sends it again `GROUP_PAUSE` = 10 ms apart until the group
is empty (ESRCH), and after `GROUP_TRIES` = 100 tries (1 s) sends KILL. Both numbers are GUESSes: no record states them; 10 ms is
well past a fork-to-exec window and 1 s well past a TERM handler's exit (`stop.rs`'s `STOP_WAIT` measures the handler in
milliseconds). Weighed: KILL at once (a member that handles TERM gets no cleanup), and no bound (a member ignoring TERM would hold
the landing forever).
A stopped landing's TERM handler (`stop.rs`, `stop_groups`, 477 T266) ends each group it holds - its gates and cohort - by the
same `end_group` after its first TERMs; its own group, of which the landing is a member, keeps its one TERM. A held leader no
thread has reaped yet keeps its group answering, so such a stop can take the full 1 s before its KILL, well within `STOP_WAIT`.
