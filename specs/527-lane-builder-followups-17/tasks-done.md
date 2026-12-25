# 527-lane-builder-followups-17 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T15 [detection] [bugfix] [kind: local/tooling] the filing of a page tree lays each commit on staging one by one and stops at a commit whose conflict the tree's own later merge of staging has settled already, so finished page work cannot be filed: pages3 on 2026-12-24, at research/questions/0268, three sessions in a row, though each had merged staging without a conflict left
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T16 [detection] [kind: docs/tooling] MEASURED_MAX_BUILDERS takes the last two rulings it lacks, held by 503 T42: entries 2.12 (the host's io is reported, not deciding, 2026-12-05) and 2.15 (the parallel builders the measurements support are pre-approved, 2026-11-26) of docs/gm-rulings/part-2.md, their words copied whole into specs/503-top-level-tidy/rulings-2026-12-05/part-2.md and rulings-2026-11-26/part-2.md, the rule in its card, the files named in its history; and count_recorded's words that a kill by the memory guard sends a count back come out, since they are not the GM's (516 T80's report) and RN-255 rules that the limits stay up through such kills: what grew is found and mended; before 503 T73
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T33 [bugfix] [kind: local/tooling] make procedure-close refuses docs/generated/make-targets.html as out of a conversion's scope though the hand-in itself regenerated it: rust/gate/crates/land_hand_in/src/hand_in/page.rs writes the page into any hand-in that changes the Makefile, and rust/gate/crates/plan_procedure/src/procedure/close/scope.rs (out_of_scope_at) allows no such file, so 524 T58 (e029ccf0f5, one citation line changed in the Makefile) could not be closed out by 526 T07; allow the page where the same commit changes the Makefile
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
