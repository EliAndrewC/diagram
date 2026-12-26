## The hand-drawn maps frozen (2026-08-16)

- **Weighed**: the maps kept to each new rule, with the engine held to their old output, against leaving them as exhibits.
- **Taken**: `never_drawn`, `converted_not_mended` and `file_read_only`. The GM decided it;
  no file holds his words, and the migration plan recorded it that day (`F503/sorting/guidance-programs/migration-plan.md`, part 1, lines 53-73).
- **Reopens**: conversion given up for a tier.

## One tree or two (2026-08-30, 161)

- **Weighed**: one tree for every map, against one for the live maps and one for the frozen; and, for telling the two
  apart, the tree a map stands in or its tier.
- **Taken**: `tree_decides` and `folder_moves`.
- **Rejected**: one tree for every map: nothing in its folders said which maps were frozen, so a live hamlet and an exhibit could not be
  told apart without opening a file (`specs/161-pool-per-map-folders/spec.md`, User Story 2).
- **Rejected**: the tier deciding it: a tier can hold maps of both kinds, as `hamlets/` did (the same spec, Edge Cases).
- **Reopens**: a third state between live and frozen.
- **Measurements**: the first count
  - `2026-12-23T18-22-17Z`: 19 maps are frozen; 3 commits have changed a record among them since 2026-08-31, each of the three a
    move of folders or of pointers

## A frozen map that breaks a later rule: ruled here, or with the new rule (2026-12-25, 528 T92)

- **Weighed**: `converted_not_mended` kept beside `NEW_RULE_LANDS_IN_GENERATOR`, which says the same, against one owner.
- **Taken**: one owner, `NEW_RULE_LANDS_IN_GENERATOR.inherited_on_conversion`; `converted_not_mended` is off this card.
- **Reopens**: a frozen map that needs a treatment the other hand-drawn maps do not.
