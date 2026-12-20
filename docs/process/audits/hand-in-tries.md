---
kind: adopted
title: a lost swap of staging carried onto its new tip at most three times by a hand-in
for: a hand-in lands on staging although another hand-in or a tier moved it between the commit and the swap, and a writer in a loop cannot hold a builder's end forever
measured: unmeasured
first-audit: the count of hand-ins that carried a lost swap, and how many times each, from the hand-in's swap Phase lines once hand-in-base is staged (461 T142's switch)
measurement: none yet - no hand-in has run at staged
command: jq -c 'select(.src=="hand-in" and .step=="swap")' "$(git rev-parse --git-common-dir)"/l7r-events/*.jsonl
falsifier: a hand-in that stopped after its carries while hand-ins were landing normally
threshold: 1 such stop (GUESS)
cost: one no-commit apply and one commit a carry, in the builder's own tree
last-audited: never
cadence-days: 30
covers: HAND_IN_TRIES
---
The hand-in onto `staging` (`rust/gate/crates/land_hand_in/src/hand_in/staged.rs`, feature 461 T133, plan D17 step 4) commits the
work on `staging`'s tip and moves `staging` by git's compare-and-swap (plan D16). A swap is lost only when another writer - a
hand-in, the taking of main, a tier's ejection - moved `staging` in the span between that commit and its swap, seconds; the commit
is then carried onto the tip that stands and the swap tried again. `HAND_IN_TRIES` = 3 is a GUESS: no record states a number, and
it is `TAKE_TRIES`' reading (`take-main-tries.md`). Weighed: no bound (a writer in a loop would hold the builder's end forever,
with nothing said), and none at all (every hand-in that met another's would stop for a turn a carry serves). Past the bound the
work is left as a stop, and `make builder-done` run again applies it onto the tip as it is then (461 T146's resume).
