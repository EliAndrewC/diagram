# Tasks - feature 497, 494's overflow at its task cap

## Tasks
- [ ] T01 [bugfix] [kind: local/tooling] the heartbeat says work has waited hours to reach develop when the oldest waiting hand-in is minutes old: on 2026-12-19 at 16:16Z and 16:22Z it said 121 and 127 minutes "to reach develop (3279e371e4)", while develop had taken green snapshots since 15:30Z and last moved at 16:04Z, and the one hand-in waiting for promotion, 494 T83 (7df6c9c432), was made at 16:16Z; it named batch lane-611, a validation batch, as what the wait is for, though its work is on develop already. The clock (heartbeat::stall_in, read by rust/gate/crates/lane_watch/src/wake.rs and watchdog/stall.rs) starts at the oldest hand-in not yet on develop, or at the last move of develop where that is later, and the line names only what promotion waits on. Cause not looked into past those files. A test with those times
      research: rendering
