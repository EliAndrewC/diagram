# BUILDER_SCHEDULING_POLICY: the next builder task is the scheduling policy's pick

## The decision

The next builder task is the scheduling policy's pick (`docs/settings/builder-policy.txt`): `make builder-next` and `make builder-done`'s first step name it, a departure from it is stated with its ground on a `SCHED_OK` line, and `make builder-brief` refuses a departure without one.

Label `CONVENTION`: the row gives the policy's place (461 T82, FR-011) but quotes no ruling of the GM's on it.

## A run list's follow limits by the kind of change (477 T348)

The GM, 2026-12-10 (`specs/477-lane-builder-followups/request.md`; split from 477 T344, whose run list it limits): under `make
pool-run FOLLOW=1` a listed task's KIND (its `[kind: <kind>/<domain>]` tag, 477 T343) sets its own follow DEPTH and COUNT CAP; the
system-wide pair (`make tiers`' `run-follow-depth`, `run-follow-cap`) applies only to a task with no kind or a tag that does not
read; a task's own depth in the list (`TASKS="477 T343:3"`) stands over its kind's, and a follow-up takes its parent's depth left
less one (the countdown). The cap counts the follow-ups joined under the kind of the task that shook them out, as `make
pre-review-figures` rolls a follow-up up to its parent (`BUILDER_PRE_REVIEW`, "Follow-ups by the kind of change"). The numbers
live at `rust/guard/shared/src/change_kind.rs` `KINDS`, read by `change_kind::follow`; each is a `GUESS` read off its kind's
expected follow-ups, retuned when the pre-review trial's check-ins (477 T304, T305) measure each kind's rate.

| kind | expected follow-ups a landed change | follow depth | count cap | why | label |
|---|---|---|---|---|---|
| `structural` | 1.5 | 3 | 12 | the most expected, falling fast as the parts settle: followed deepest | GUESS |
| `mechanism` | 0.8 | 2 | 8 | the system-wide default's depth, falling as it is first used | GUESS |
| `local` | 0.1 | 1 | 2 | near zero: a follow-up is rare and its own rarer | GUESS |
| `speed` | 0.4 | 1 | 4 | its trend is the next cost found, which a deeper run would chase without end | GUESS |
| `docs` | 0.1 | 1 | 2 | near zero | GUESS |

## Its guards

| rule | mechanism |
|---|---|
| a free pool tree is not left idle, and the builders' queue is a file code reads (feature 451 T313, T395, T297; the GM 2026-11-26: "what you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to remember to keep our tasks in flight", after the three warm trees stood idle 23% of an eight-hour window with the queue never short): `specs/<feature>/queue.txt` holds one entry a line (its tasks, kind, crates and files, what it waits on), `make queue` lists it with each state computed (landed, built, in flight, waiting, READY), and `make builder-next` and `make builder-done`'s first step name the next READY entry (the scheduling policy's pick, `docs/settings/builder-policy.txt`, 461 T82, FR-011: a `SCHED_OK: <the pick's name> <ground>` line passes it over, and `make builder-brief` refuses a departure from it) that overlaps no task holding a tree (a shared crate or path, or one under the other by whole path components; `waits=alone` only with no tree held) with its `make builder-brief` command; the coordinating session's `Stop` is blocked while a pool tree of its clone stands free, fewer than `L7R_BUILDERS` trees (3, a GUESS knob) are held and such an entry exists, naming the tree, the task and the command; a builder or any subagent, a clone with no pool, waiting or `alone` entries and a queue that cannot be read (recorded) pass; escape a line of the final message that starts `POOL_IDLE_OK: <reason>` (after a bullet or in backticks it is not taken). THE LANE'S HOLD (461 T152; three restarts of a stopped lane by hand-ins on 2026-11-28, one batch landing under a hand landing's gate): while `make lane-hold` stands over the clone's lane every PROMPT of the coordinator names it in one line - age, holder, reason, the hand-ins waiting, `make lane-release` (`clone_sync_hooks.rs`, beside the lane's unread lines; a passing Stop says nothing of it, since a Stop hook's plain output is not read by the model) - the same line ends the block where another rule holds the Stop, and once hand-ins have waited under it `LANE_HOLD_STALE_S` (1800 s, a GUESS knob: `shared::lane_hold::STALE_S`) the Stop is blocked with the release command; escape a line that starts `LANE_HOLD_OK: <reason>`; a hold nothing waits under holds no Stop | [`rust/guard/src/guards/pool_idle_hooks.rs`](../../../rust/guard/src/guards/pool_idle_hooks.rs), the queue [`rust/guard/shared/src/builder_queue.rs`](../../../rust/guard/shared/src/builder_queue.rs), the commands [`rust/gate/crates/task/src/builder_queue.rs`](../../../rust/gate/crates/task/src/builder_queue.rs); `tests/hooks/test-pool-idle-hooks.sh` (22 cases); `docs/process/audits/pool-idle-queue.md` |
