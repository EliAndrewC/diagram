---
kind: adopted
title: a lost swap of staging done again at most three times by the taking of main
for: staging takes main although a hand-in moved it during the merge, and a writer in a loop cannot hold a handout forever
measured: unmeasured
first-audit: the count of take-main runs that lost a swap, and how many times each, from the lane's log once hand-in-base is staged (461 T142's switch)
measurement: none yet - the two branches have no second writer until 461 T133 builds the hand-in onto staging
command: grep -c take-main "$(git rev-parse --git-common-dir)/l7r-lane/lane.jsonl"
falsifier: a taking that gave up after its tries while hand-ins were landing normally
threshold: 1 such refusal (GUESS)
cost: the handout or tier step that runs the taking (make builder-tree, the lane's runner), one merge a try
last-audited: never
cadence-days: 30
covers: TAKE_TRIES
---
The taking of main (`rust/gate/crates/land_carry/src/take_main.rs`, feature 461 T131, plan D18) merges `origin/main` onto
`staging`'s tip and moves `staging` by git's compare-and-swap (plan D16). A swap is lost only when another writer - a hand-in, a
tier's ejection - moved `staging` during that one merge, which takes seconds; the taking then merges again on the tip that stands.
`TAKE_TRIES` = 3 is a GUESS: no record states a number. Weighed: no bound (a writer in a loop would hold a handout forever, with
nothing said), and one try (every hand-in that lands during a merge would refuse a handout that a second merge serves).
