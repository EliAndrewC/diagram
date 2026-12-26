---
kind: adopted
title: main's copies of changes the branch holds are taken by steps, the branch's side kept
for: a batch that ejected or held out a change lands the rest on main as picks, and taking that main back never conflicts with the same change
measured: 2026-12-18
first-audit: the takings of main that stopped on a file only copies touched, from the lane's log, two weeks after this lands
measurement: docs/process/MAIN_COPIES_TAKEN_BY_STEPS/measurements/2026-12-18/489-t84-main-copies/results.md
command: python3 docs/process/MAIN_COPIES_TAKEN_BY_STEPS/measurements/2026-12-18/489-t84-main-copies/classify.py
falsifier: a take-main conflict filed in a file main's own commits never touched, or a change of main's own found missing from staging after a taking by steps
threshold: 1 such taking (GUESS)
cost: two git logs a taking where main holds no copy, about one merge a step where it does
last-audited: never
cadence-days: 30
---
The taking of main (`rust/gate/crates/land_carry/src/take_main.rs`, its steps `take_main/copies.rs`, 489 T84 and T83) merges
`origin/main` onto `staging`, and onto `develop` for a builder's own base. Where main holds copies of changes the branch holds, each run
of copies is joined with the branch's own tree whole and each run of main's own commits is merged as before.

Set aside: landing `develop`'s own commits with a revert of the ejected one, since that revert would come back with main and take off
`develop` a change that is fixed on top there (477 T644); and taking main back the moment the batch lands, which the lane does already
(`after_push`) and which stopped on 2026-12-18 in the second of lane-587's push.

How a validation repair should come back, measured by 497 T42 (`docs/process/FIXUP_MERGED_BY_ITS_BUILDER/measurements/2026-12-19/497-t42-validation-repair-return/results.md`,
2026-12-19): 60 of 429 takings of main stopped on a conflict, 48 of them holding a batch's fix-up. Merging the batch's branch into `staging` at the
fix would have left 7 of those 48 to stop after the landing. Recommended to the GM and not built: 497 T48 is held for their answer.
