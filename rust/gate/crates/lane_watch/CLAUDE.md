# `rust/gate/crates/lane_watch/` - what wakes the coordinating session

`make watchdog`, the session's one wake-up, and `make lane-wait`, whose poll it runs. Why the session was woken, or was not, begins here.

| crate | look here when | builds on |
|---|---|---|
| `lane_watch` | a wake missing, repeated or wrong | `Cargo.toml` |
|  | `wake.rs`: what `make lane-wait` wakes for, and its knobs; `wake/step.rs` one poll |  |
|  | `wake/quiet.rs`: the lines held back while the runner gives out the work |  |
|  | `wake/promotion.rs`: a repair nobody holds; `drained.rs` the lane empty; `owed_now.rs` a runner given up, a fix-up overdue |  |
|  | `watchdog.rs`: the watch, its log `l7r-lane/watchdog.jsonl`; `watchdog/find.rs` every finding it asks for |  |
|  | `watchdog.rs`'s stand-in: the watch the stall watchdog starts while no session's own runs; its log's reading and `down` are `l7r_lane::lane_wake::watchdog` |  |
|  | `watchdog/apart.rs`: the reads that take memory, each made by a short-lived child, `l7r-gate lane watchdog ask <what>` |  |
|  | `watchdog/pick.rs`: a free tree with work offered; `orphan.rs` a held tree with no builder; `heal.rs` one it frees itself |  |
|  | `watchdog/stall.rs`: a red or a hand-in left standing; `stall/placed.rs` a red already in hand |  |
|  | `watchdog/progress.rs`: a run too slow, a branch that does not move; `progress/stuck.rs` a standstill of `develop`, its helper's and then the session's; `progress/live.rs` their readers |  |
|  | `watchdog/twice.rs`: what a run compiled twice, by the event logs' rows; `twice/live.rs` its readers |  |
|  | `watchdog/flag.rs`: a slow run's flag, open until answered; `flag/figures.rs` `make slow-run` |  |
|  | `watchdog/idle.rs`: promotion with work waiting and nothing in test; `idle/live.rs` its readers |  |
|  | `watchdog/urgent.rs`: an urgent question of the GM's left unsaid |  |
|  | `watchdog/research.rs`: a research place empty with work waiting |  |
|  | `watchdog/line.rs`: the status line against the settings and the GM's priorities; `line/live.rs` its readers; `line/gone.rs` a priority whose box moved, closed or is lost |  |
|  | `watchdog/still.rs`: a command that stands still; `disk.rs` no hourly disk sweep ended; `disk/filling.rs` one that frees nothing while the disk fills |  |
|  | `watchdog/stray.rs`: old code still run from a tree behind `develop`; tools built into a folder nobody owns |  |
|  | `watchdog/hooks.rs`: a hook slow past 3 seconds in a real share of its runs, with its slowest step |  |
|  | `watchdog/hooks/runs.rs`: how often each hook ran in the last day, from the event logs |  |
|  | `watchdog/hooks/stall.rs`: a moment the machine stood still, told by the sampler's pressure: its record and its count |  |
|  | `watchdog/guard.rs`: the watchdog's guard gone (the guard itself is `l7r_lane::lane_wake::watchdog::guard`); `restart.rs` `make watchdog-restart`, and a new build taken unasked |  |
|  | `watchdog/desk.rs`: what goes to a helper in place of waking the session, and what of its report wakes it; `make desk`; `desk/settle.rs` what is asked again before a helper starts |  |
|  | `watchdog/looks.rs`: the looks at process changes asked for; `looks/asked.rs` the agent they ask for, started and ended |  |
|  | `watchdog/judge.rs`: `make watchdog-report` |  |
|  | `turns.rs`: the session's turns counted by day and cause, `make session-turns` and the status line's day past the bar |  |
|  | `turns/screen.rs`: the turns that drew a line on the GM's screen, `make screen-turns` |  |
|  | `turns/drawn.rs`: everything drawn that the GM did not ask for, `make screen-drawn` |  |
|  | `passed_over.rs`: the tasks started before a weightier one, `make passed-over`; `worth.rs` a task's worth, `past.rs` the queue as it stood, `starts.rs` the pool's log, `free.rs` what kept a task |  |
