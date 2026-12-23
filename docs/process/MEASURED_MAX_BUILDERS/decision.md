# MEASURED_MAX_BUILDERS: the number of builder trees kept busy is a set count

## The decision

The number of builder trees the coordinating session keeps held is a set count, the setting `builders` (`make builders-set`; 4 where none is recorded, an interim GUESS knob: its row under Its knobs; 3 before feature 461 raised it, `history.md`), up to which the pool-idle Stop fills the pool and past which it holds nothing.

Label `CONVENTION`: the row quotes the GM on keeping tasks in flight, not on their number, which it labels a GUESS knob.

## Its guards

| rule | mechanism |
|---|---|
| a free pool tree is not left idle, and the builders' queue is a file code reads (feature 451 T313, T395, T297; the GM 2026-11-26: "what you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to remember to keep our tasks in flight", after the three warm trees stood idle 23% of an eight-hour window with the queue never short): `specs/<feature>/queue.txt` holds one entry a line (its tasks, kind, crates and files, what it waits on), `make queue` lists it with each state computed (landed, built, in flight, waiting, READY), and `make builder-next` and `make builder-done`'s first step name the next READY entry (the scheduling policy's pick, `docs/settings/builder-policy.txt`, 461 T82, FR-011: a `SCHED_OK: <the pick's name> <ground>` line passes it over, and `make builder-brief` refuses a departure from it) that overlaps no task holding a tree (a shared crate or path, or one under the other by whole path components; `waits=alone` only with no tree held) with its `make builder-brief` command; the coordinating session's `Stop` is blocked while a pool tree of its clone stands free, fewer than `L7R_BUILDERS` trees (3, a GUESS knob) are held and such an entry exists, naming the tree, the task and the command; a builder or any subagent, a clone with no pool, waiting or `alone` entries and a queue that cannot be read (recorded) pass; escape a line of the final message that starts `POOL_IDLE_OK: <reason>` (after a bullet or in backticks it is not taken). THE LANE'S HOLD (461 T152; three restarts of a stopped lane by hand-ins on 2026-11-28, one batch landing under a hand landing's gate): while `make lane-hold` stands over the clone's lane every PROMPT of the coordinator names it in one line - age, holder, reason, the hand-ins waiting, `make lane-release` (`clone_sync_hooks.rs`, beside the lane's unread lines; a passing Stop says nothing of it, since a Stop hook's plain output is not read by the model) - the same line ends the block where another rule holds the Stop, and once hand-ins have waited under it `LANE_HOLD_STALE_S` (1800 s, a GUESS knob: `l7r_lane::lane_hold::STALE_S`) the Stop is blocked with the release command; escape a line that starts `LANE_HOLD_OK: <reason>`; a hold nothing waits under holds no Stop | [`rust/guard/builders/src/guards/pool_idle_hooks.rs`](../../../rust/guard/builders/src/guards/pool_idle_hooks.rs), the queue [`rust/guard/shared/queue/src/builder_queue.rs`](../../../rust/guard/shared/queue/src/builder_queue.rs), the commands [`rust/gate/crates/task_brief/src/builder_queue.rs`](../../../rust/gate/crates/task_brief/src/builder_queue.rs); `tests/hooks/test-pool-idle-hooks.sh` (22 cases); `docs/process/audits/pool-idle-queue.md` |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `BUILDERS`, the default of the setting `builders` (shared `builder_queue.rs`) | 4 | GUESS, interim | memory and CPU stall by builder count (the sampler, 2026-11-28) and throughput through the lane (461 T35) |
| `CAP`, the builders in the pool's cap where none is recorded (shared `builder_pool.rs`) | 4 trees | GUESS (451 T285) | the builder count worth running (451 T284) and each tree's cache, about 9 GB |
