---
kind: adopted
title: the builders active on the status line's head
for: the status line's head reads `<Y> / <X> builders` (`active` dropped by 499 T44, the GM 2026-12-20; its words the format in docs/settings/status-line.jinja), Y the pool's held builders' trees a live builder works in (501 T68, `l7r_queue::handout::idle::at_work`): a live `claude` process whose working directory (`/proc/<pid>/cwd`) lies in the tree, or, for a session's in-process builder, a line of the event log carrying the tree as `tree` within LIVE_S (492 T02) with no end recorded since - read cheaply on each 10 s refresh by opening only the event files modified within LIVE_S and reading only their last TAIL bytes, and none where every tree is answered by its process or its end; the held trees with no builder are named after the count, `3 / 8 builders (empty: b1, b2)`; the builders the lane's runners started, which the builder count does not bound (468 T219), stand after Y as one sum, `6 + 1fix / 6 builders` (499 T81; by kind before it, LR, FU and CR) - and the run list's tasks that will get a builder as one frees follow, `6 / 6 builders active, 17 queued` (rust/guard/shared/queue/src/builder_queue/policy/queued.rs, 489 T72)
measured: 2026-12-12
measurement: the busiest feature file, `477-lane-builder-followups.jsonl`, holds 259,301 bytes in its lines stamped 19:56Z to 20:11Z on 2026-12-12, 15 minutes of five builders at work (484 lines, 84,356 bytes of them other than Phase lines; measured 21:15Z; 477 T417's plan said 98,240, which no reading of the window gives), so TAIL's 4 MiB holds some sixteen times LIVE_S's window; LIVE_S's 900 s sits past the 600 s a builder's longest foreground call runs without writing a line (the guard's 600,000 ms foreground rewrite, `scripts/container/builder/common.md`'s FOREGROUND); not measured: how long a live builder goes between lines in practice, or the refresh's added time
command: awk -F'"t":"' '{split($2,a,"\""); if (a[1] >= "2026-12-12T19:56" && a[1] < "2026-12-12T20:11") n += length($0) + 1} END {print n}' <git common dir>/l7r-events/477-lane-builder-followups.jsonl; make rust-test CRATE=rust/gate/crates/lane ONLY="segment::"
falsifier: the GM, or a session, reading Y under the builders at work (a live builder's gap between lines past LIVE_S, or its window's bytes past TAIL), or over them for more than LIVE_S after a builder ends (a held tree's stale holder counted); or the queued count differing from the run list's tasks open, not held, not in flight and not waiting on a held task; or the redraw's segment timing out (`~/.cache/usage-cap-segment/failures.log`) with the reading in it
threshold: one such misreading reported, or one feature file's 15 minutes of lines over 1 MiB (a quarter of TAIL); every one a GUESS
cost: at each refresh, a directory listing of l7r-events/ and at most TAIL bytes read from each file modified within LIVE_S, and a listing of /proc with one readlink a process (477 T745, not measured); since 489 T72 the runners' repairs (0.13-0.19 s) and the queued count (1.09-1.23 s) of a refresh of 3.2-4.2 s, wall, an unoptimized test build over the live pool, 5 runs each at load 17 to 36, 2026-12-18 - in the refresh, which the redraw never waits for past 0.2 s; Y lags a builder's death by up to LIVE_S
last-audited: never
cadence-days: 30
covers: LIVE_S
covers: TAIL
---

<!-- PROCESS: STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed -->
The GM, 2026-12-12, `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`: "instead of `X build
slots`, it will say `Y / X builders active`".
Both knobs are GUESS knobs set by 477 T417; the 15 minutes' bytes is the one figure measured. Weighed and not built: reading the
session's transcript as `make builder-status` does (the status line's refresh has no session to name), and `ps` over the
container's processes (a runner's headless builder and a session's are not told apart by task there, and it costs more on each
refresh than the event log's tail). 477 T745 reads the processes after all, but by tree, not task: a process whose working
directory lies in a held tree is that tree's builder at work, whichever started it, read from `/proc` with no `ps`.

<!-- PROCESS: STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart, STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held -->
489 T72 (the GM 2026-12-18, `specs/489-lane-builder-followups-2/request.md`: "instead of saying e.g. `7 / 6 builders active` then when
there is a lane repair builder running, I'd prefer to see e.g. `6 + 1LR / 6 builders active`"; "`6 / 6 builders active, 17 queued`").
The count read 26 on the live pool at 13:22 local time, the run list's 36 tasks left less those in a tree and the two a hand-in left
open to their rests. Reading the hand-ins of the listed features alone took 0.43-0.59 s and miscounted a wait on another feature's task. It can stand above what `make builder-next` offers that minute: an overlap with a held tree ends by itself and is not
read as a hold. Weighed and not built: asking the whole ranking (`policy::ranked`), which also passes over work for such overlaps.

<!-- PROCESS: STATUS_LINE_SAYS_EACH_ONCE.said_once -->
489 T87 (the GM 2026-12-18, `specs/489-lane-builder-followups-2/request.md`, "the status line says each thing once": "I don't want to see
the same information represented in two places"): a builder a stage's phrase names as running - a repair read `r624 running`, the
open batch's `fix-up` - has no mark after Y; the mark stands for one no phrase names (a repair the phrase reads queued, a parked
batch's fix-up).

<!-- PROCESS: STATUS_LINE_SAYS_EACH_ONCE.one_stage_at_a_time -->
494 T47 (the GM 2026-12-19: "if something has not reached develop yet then it shouldn't be counted as queued for validation, and if
it's queued for validation then surely it's already reached develop and thus isn't queued for promotion, right?"): the line's two
stage counts hold a hand-in once - on `staging` alone it is promotion's, once `develop` holds it validation's
(`rust/gate/crates/lane/src/lane.rs`'s `Queued`). 489 T87 had kept it in both. `make lane` says the same split of its `<m> waiting`:
`4 waiting (1 for promotion, 3 for validation)`.

501 T68 (2026-12-22): the line read 6 builders with 3 at work. A held tree counted for a recent line of its task, for one naming it as
its `clone` (477 T745), or for any process in it, so the trees of four builders stopped at their context cap read as at work, which hid
that they stood empty. Only a live `claude` in the tree counts now, or an in-process builder's own line; the rest are named. A tree whose
restart is under review was counted since 497 T21; it has no builder in it, so it is named too.

2026-12-24 (the GM: "If B9 isn't really idle, then can we fix whatever bug is causing it to show up as being empty in my status line?"):
a held tree with no builder whose every task stands under `make pool-hold` reads `waiting: b9`, not `empty: b9`, and the watchdog names
it neither as empty nor as an orphan (`watchdog::orphan::on_hold`). A hold whose date has passed counts as none.
