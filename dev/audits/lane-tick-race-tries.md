---
kind: adopted
title: the lane's ticks of hand-ins main holds pushed again on the new main at most three times when their push loses a race
for: the ticks of tasks main already holds (the direct route's step 4, the lane's other-route tick step) reach main when another push moves main between their commit and their push, instead of being owed to the session
measured: 2026-12-02
measurement: one lost race on 2026-12-02 (468 T69's motivating case: main stood at the racing commit, the ticks never pushed, owed to the session); the red-first test the_ticks_push_that_loses_a_race_is_ticked_again_on_the_new_main_and_pushed failed on the old code
command: grep -n 'each lost a race' "$(git rev-parse --git-common-dir)"/l7r-lane/lane.jsonl
falsifier: a tick step that gave up after its tries ("main moved under them: 3 pushes, each lost a race") - the bound too low, or main moving without rest
threshold: 1 such give-up in thirty days (GUESS)
cost: one fetch, one reset and one commit of the ticks again for each lost race, in the lane's tree; nothing on a push that wins
last-audited: 2026-12-02
cadence-days: 30
covers: RACE_TRIES
---
`l7r_gate_lane::snapshot::direct::tick_held_by` (468 T69) pushes its ticks; where the push is refused and origin's main, fetched,
moved on from the tree's base, the tree is reset to the new main and the whole attempt - the arbiter's settle, the ticks, the commit -
made again, so a task the new main ticks already is ticked no more. A refusal with main unmoved is said at once, as before.
`RACE_TRIES` = 3 pushes in all is a GUESS: the one race seen was a single lost push, and three bounds the step where main moves without
rest. Weighed: no retry (every lost race owed to the session, the 2026-12-02 case); an unbounded one (a main that never rests would
hold the lane's step forever). Written by 474 T40 (2026-12-02), after the constant reached main with no entry by the staged route.
