---
kind: adopted
title: a lost swap of staging carried onto its new tip at most ten times by a hand-in, and no hand-in waits for another
for: a hand-in lands on staging although another hand-in or a tier moved it between the commit and the swap, and a writer in a loop cannot hold a builder's end forever
measured: 2026-12-23
first-audit: two days after the coordinator's tool holds it, the hand-ins stopped on lost swaps and the minutes from each one's start to its freed tree, by the command
measurement: docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t01-hand-in-steps/results.md
command: docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t01-hand-in-steps/steps.sh <from> <to>
falsifier: a hand-in that stopped after its carries while hand-ins were landing normally
threshold: 1 such stop (GUESS)
cost: one no-commit apply and one commit a carry, in the builder's own tree
last-audited: 2026-12-23
cadence-days: 30
covers: HAND_IN_TRIES
---
The hand-in onto `staging` (`rust/gate/crates/land_hand_in/src/hand_in/staged.rs`, feature 461 T133, plan D17 step 4) commits the
work on `staging`'s tip and moves `staging` by git's compare-and-swap (plan D16). A swap is lost only when another writer - a
hand-in, the taking of main, a tier's ejection - moved `staging` in the span between that commit and its swap, seconds; the commit
is then carried onto the tip that stands and the swap tried again. `HAND_IN_TRIES` was 3 at first, a GUESS: no record states a number, and
it is `TAKE_TRIES`' reading (`take-main-tries.md`). Weighed: no bound (a writer in a loop would hold the builder's end forever,
with nothing said), and none at all (every hand-in that met another's would stop for a turn a carry serves). Past the bound the
work is left as a stop, and `make builder-done` run again applies it onto the tip as it is then (461 T146's resume).

THE FALSIFIER FIRED, AND THE SPAN WAS CUT, NOT THE BOUND RAISED (501 T75, 2026-12-22). From 2026-12-19 to 2026-12-22, 12 hand-ins stopped
after 4 lost swaps while others landed. A carry was not the seconds this entry supposed: it wrote the `refs.json` lists and the
claims' rows whole again, a median 31 s and 208 s at the 90th percentile over 240 carries, 343 minutes in all, and `staging` moved
again meanwhile (`F501/measurements/2026-12-22/501-t75-carry-span/results.md`). A carry now writes again only what `staging`'s move
reaches (`hand_in/generated.rs`'s `Owed`), and the bound stays 3. A higher bound was weighed and declined: each further try would have
cost its builder the same minutes. To be read again two days after the landing by the same script.

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in -->
THE LINE CAME AND WENT (501 T91, 2026-12-22, to 516 T01, 2026-12-23). For a day hand-ins took turns from the reading of `staging`'s tip to
the swap, because 238 swaps were lost for 273 won in two days while each carry built and checked
(`F501/measurements/2026-12-22/501-t91-hand-in-turns/results.md`). The turns summed to 3,467 minutes of
waiting over 162 hand-ins (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t01-hand-in-steps/results.md`). The GM, 2026-12-23, questioned
the line itself (`F516/request/01-2026-12-23-a-hand-in-confirms-it-does.md`, "2026-12-23: a step added to every builder for a fault
seen once; the checklist it must pass (RN-242)"). The cause was the work done between the tip and the swap, so that work went and
the line with it: a hand-in checks, tests and builds nothing. Its work is still a commit from its first step (`kept_work.rs`), and a
move of `staging` in `specs/` alone, outside the features the work touches, costs the swap and no more (`past_filing.rs`).

`HAND_IN_TRIES` = 10 since 516 T01, a GUESS. The higher bound declined above would have cost the builder minutes a try; a carry is a median
3 s now, 9.6 s at the 90th percentile over 670 of them, and a stop costs its builder a whole run again.

A STOP WHOSE BUILDER HAS ENDED IS NOT RUN AGAIN BY THE LANE, left for more data (501 T81, 2026-12-24). With T91 live one hand-in of 24 that
lost four swaps in a row had no builder left to run it again, and reached `staging` some 4 hours on; after 516 T01 none was seen
(`F501/measurements/2026-12-23/501-t81-lost-swap-stops/results.md`). 519 T41 (now S1281) was to count again.

COUNTED AGAIN, AND THE SECOND RUN IS NOT BUILT (S1281, 2026-12-26). In the two days from 516 T01, with 770 swaps won, three hand-ins
stopped on the bound, which is this entry's falsifier. Each was run again by its own builder and won 4 to 10 minutes later; none was left
without one, so a second run by the lane would have had nothing to do
(`specs/open/standalone-tasks/measurements/2026-12-26/s1281-lost-swap-stops/results.md`). All three came while a carry took a median 51 s from its settle
to its tick (a longer span than the carry step alone); from 2026-12-25T06:45Z to 12-26T07:00Z that took 21 s and nothing stopped, so the
bound stays 10. What would reopen it: one stop whose builder has ended, shown by `stops.sh <from> <to>` beside that file as a stop with no
win after it.
