# `rust/gate/crates/lane_dispatch/` - the `lane_dispatch` crate

One of the seven crates `lane` was split into (494 T35), its rows moved out of `rust/gate/crates/lane/CLAUDE.md`.
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise, `lane_<x>/src/...` another lane crate's.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

This file is the crate's index; its rows by topic are split into parts (477 T423, make quick's md-size bar), each opening
with when to load it - a new entry goes in its topic's part:

| part | its rows |
|---|---|
| this file | every other row |
| [`guide/01-dispatch-rows.md`](guide/01-dispatch-rows.md) | the `dispatch` rows (`dispatch.rs`, `dispatch/`), rolled over at the md-size bar (477 T423) |

| crate | look here when | builds on |
|---|---|---|
| `lane_dispatch` | the agents the lane starts (`dispatch.rs`), the pick a free tree is offered (`offer.rs`), the sweep between batches (`moves.rs`), a repair answered moot (`moot.rs`), the tier review's bundle and record (`review.rs`); | core, lane_base, process_checks, land, reviews, task |
|  | `review.rs` and `review/` (the tier review's carry: its filings, their commit, the fold of a trivial finding): `src/review/CLAUDE.md` |  |
|  | `moot/on_main.rs` (477 T115, r329): an open, ejected repair whose every change stands on `origin/main` (`moot.rs`'s `on_base`: its patch there, its added code lines standing) closed as `make repair-moot` closes it, its reason `moves.rs`'s `ON_MAIN_REASON` - by the runner's sweep after every step (a `move` line `moot`) and by `make builder-next` before it reads the queue (`moves::before_next`, `src/lib.rs`'s `task_verb`); an entry a pool tree holds, an arbiter's ruling asking work, a fix-up, an unejected entry or a change on `staging` alone left |  |
|  | `moot.rs`'s `filed` (477 T127, folded): an ended batch's fix-up whose stopped carry `lane_batch/src/fixup_carry.rs`'s `kept_or_filed` files as an integrate repair answered moot by that filing, its done refs parked at `refs/l7r/fixup-ended/<id>` - lane-280's r331 stayed for a hand `make repair-moot` beside r333 |  |
|  | `moot.rs`'s `develop_evidence` (477 T135, r335): a `why` `develop` repair (develop's own red, no change named) answered moot by `make repair-moot` (and `builder-done ALREADY_BUILT=`) where a green full correctness run after its filing is of a snapshot holding its batch's red snapshot, its evidence `on` `staging` |  |
|  | `moot/carried.rs` (477 T166, r359) `make repair-moot R= REASON= BY=<commit>`: a round arbiter's repair whose ruling's route a named hand-in carried out closed moot on it - one hand-in `done` line naming the commit, not an ejected change, handed in after the change's first eject, on `origin/main` or `staging` (by patch-id) - its moot line `carried_by` that commit |  |
|  | `moot/ruled.rs` (477 T532, r521) `make repair-moot R= REASON= RULING=ask:<trigger>`: a repair the round arbiter ruled moot closed on that ruling, no evidence of its own asked - the row read as `make lane-end` reads one (`lane/src/end.rs`'s `roots`, `ruling`), its verdict `continue` or `accept`, its `why` or `what` naming the repair whole and the word `moot`; its moot line `ruling` the trigger |  |
|  | `moot/cited.rs` (477 T653, r576) `make repair-moot R= REASON=`: a round arbiter's repair whose ruling asks work closed where a commit of `origin/main` or `staging` since its filing names the repair whole and cites an `ask:<trigger>` the coordinator's `arbiter.jsonl` rules `continue` or `accept`; its moot line `cited_by` the commit, `on` its branch, `ruling` the trigger; its tests `moot/cited/tests.rs`, and flow case 8 (`lane/src/flow/tests/repair.rs`) the repair's hand-in from its task's tree |  |
|  | `offer.rs` (468 T184): `make lane-wait` wakes once where a pick or next pick (`Idle::next`, 468 T185) `make builder-next` offers with no builder in flight, not offered as the wait started, has stood `LANE_OFFER_GRACE_S` (600 s, a GUESS knob), no handout refusal standing; and `runner::on_hand_in_check_tier` starts the correctness tier for `make file-staged` too |  |
|  | `offer.rs`'s `pick` (477 T134): no pick offered while every take is refused for the clone's own commits (`l7r_queue::handout::Refusal::Clone`) |  |
|  | `offer.rs`'s `free_pick` (477 T398): the work a FREE tree would be offered now, builders in flight or not, walked as the pool-idle Stop walks it (the held trees and their count as the handout reads them; none where the handout refuses every pick, under a pause, or with no free tree on disk) - the watchdog's "a free tree with work offered" |  |
|  | `offer.rs`'s `walked` (477 T602): a pick `make builder-brief` refuses as built already (`l7r_gate_task::builder_brief::offered::built`) passed over by the watchdog's free pick and the runner's walk alike, as `make builder-next` passes it; its test `a_free_tree_is_offered_no_pick_the_brief_refuses_as_built` |  |
|  | `offer.rs`'s `grounded` (497 T72): the runner's pick below one it holds back carries `SCHED_OK="<that pick> refused by the handout"` in its brief's command; and `dispatch/run.rs`'s `next` briefs nothing while another command has the task's briefing lock; flow case `lane/src/flow/tests/light.rs` |  |
