# The map work checklist
<!-- PROCESS: TASK_APPROACH_ANSWERED.map_work_questioned -->

Load this file when: you add a kind of thing to a map, a rule of placement, a check, a probe or a new file the engine reads; or you
change a page, the pool, or a test that draws a map; or you leave a decision open; or you draw a new map,
convert a kind of map, or start a tier's generator; or you change what a map says of how a place was.

Answer the questions of your occasion in the task's plan section, a line each. Each names the decision it holds; `make process-rule
RULES="<IDENT>.<rule>"` prints the rule with its reason. No tool asks these questions.

## A new kind of thing on a map

1. **What may it lie over, and what may lie over it?** Name the one place that says so, the footprint recorded for it (every part, as
   drawn), where the ground it lays is entered, and what its caption may cover.
   <!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.new_kind_questioned -->
   <!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.keepouts_named -->
   <!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.overlap_forbidden_unless -->
   <!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.captions_too -->
   <!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.one_registry -->
   <!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.every_builder_writes -->
   <!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.outline_recorded -->
2. **What kind does the page call it?** Every mark of it carries that key, and the key has its account.
   <!-- PROCESS: DRAWN_INK_HAS_A_KIND.new_mark_questioned -->
   <!-- PROCESS: DRAWN_INK_HAS_A_KIND.mark_tagged -->

## A rule of placement, new or changed

3. **Which one test keeps it, and which placer asks it, of the shape as it will finally stand?** A check of the finished map calls the
   same test. <!-- PROCESS: MAP_RULE_KEPT_BY_ITS_PLACER.rule_named_in_plan -->
   <!-- PROCESS: MAP_RULE_KEPT_BY_ITS_PLACER.asked_before -->
   <!-- PROCESS: MAP_RULE_KEPT_BY_ITS_PLACER.one_test_shared -->
   <!-- PROCESS: MAP_RULE_KEPT_BY_ITS_PLACER.asked_when_final -->
   <!-- PROCESS: MAP_RULE_KEPT_BY_ITS_PLACER.judgment_to_reviewer -->
4. **Does its stage keep ground clear, or fill what is left?** So does it run before the houses or after them? A change of order is
   settled here before any edit, and the commit names the stage that moved. <!-- PROCESS: PLACEMENT_STAGE_ORDER.order_on_paper -->
   <!-- PROCESS: PLACEMENT_STAGE_ORDER.reserve_before -->
   <!-- PROCESS: PLACEMENT_STAGE_ORDER.fill_after -->
5. **What does it measure from?** A gap: from outline to outline, asked of both shapes. A district or a reach: from the center. Which
   test holds two things at the distance where the two measures disagree?
   <!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.measure_named -->
   <!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.both_shapes_asked -->
   <!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.center_where_right -->
6. **What does it read again for each candidate that does not change between them?** Name the index asked instead, and look for one that
   stands already. <!-- PROCESS: OVERLAP_SCAN_INDEXED_ONCE.scan_questioned -->
   <!-- PROCESS: OVERLAP_SCAN_INDEXED_ONCE.indexed_once -->
7. **What gets more room when nothing passes?** No rule is relaxed, no thing dropped and no map refused in its place.
   <!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.never_forced --> <!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.room_asked -->
8. **Which one map shows it, and which seeds are its cohort, run on the unchanged engine too?** Of a knob: how is each value shown to do
   the job, and what does each make impossible? <!-- PROCESS: ONE_MAP_PROVEN_BEFORE_MANY.each_value_shown -->
   <!-- PROCESS: ONE_MAP_PROVEN_BEFORE_MANY.tier_before_done -->
   <!-- PROCESS: ONE_MAP_PROVEN_BEFORE_MANY.baseline_first -->

## A check, a test, a filter or a probe

9. **On which known fault was it seen to fire, and what right thing did it pass?** What does it count, and does it fail when it found
   nothing to judge? <!-- PROCESS: CHECK_PROVEN_TO_FIRE.new_check_questioned -->
   <!-- PROCESS: CHECK_PROVEN_TO_FIRE.known_cases_first -->
   <!-- PROCESS: CHECK_PROVEN_TO_FIRE.accepts_something -->
10. **Whose answer does it print?** The engine's own test, called; or a copy of the rule, which is refused here.
    <!-- PROCESS: DIAGNOSTIC_OBSERVES_NEVER_RESTATES.probe_questioned -->

## A page, a map's or the research site's

11. **Was it looked at in Chrome at 200%, about 925 x 525 CSS pixels, and at 100%, about 1850 x 1050, with nothing cut short or
    clipped?** A guide to sizes: a target to click at least 32 x 32 CSS pixels, body text at least 1rem, a small-caps label at least
    0.7rem, and a bar that stays on screen no more than about a quarter of the height at 200%.
    <!-- PROCESS: PAGE_SEEN_AS_GM_READS_IT.page_questioned -->
   <!-- PROCESS: PAGE_SEEN_AS_GM_READS_IT.both_zooms -->
   <!-- PROCESS: PAGE_SEEN_AS_GM_READS_IT.nothing_cut_short -->
   <!-- PROCESS: PAGE_SEEN_AS_GM_READS_IT.nothing_clipped -->

## The pool and its files

12. **Is a map added or taken out?** Quote the GM's request for it. **Is a frozen map touched?** Its record may be read by a test, never
    run, mended or expected to pass. <!-- PROCESS: POOL_MAPS_CHOSEN_BY_GM.request_named -->
   <!-- PROCESS: POOL_MAPS_CHOSEN_BY_GM.gm_chooses -->
    <!-- PROCESS: LEGACY_MAPS_FROZEN.file_read_only -->
   <!-- PROCESS: LEGACY_MAPS_FROZEN.never_drawn -->
13. **Does a test or a tool draw a live map for its own ends?** Say how it puts the committed files back, byte for byte.
    <!-- PROCESS: COMMITTED_MAP_FILES_STEADY.files_left_as_found -->
14. **How does new code find its maps?** Through the pool walk, naming the trees and the kinds it means.
    <!-- PROCESS: POOL_SHAPE_ASKED_OF_WALK.reader_questioned -->
   <!-- PROCESS: POOL_SHAPE_ASKED_OF_WALK.trees_named -->
15. **Does the engine read a new file?** Name the line that reports it through `reads::note`, a file looked for and not found too.
    <!-- PROCESS: MAP_CACHE_SERVES_NO_STALE_MAP.new_read_reported -->

## A decision left open

16. **What would the next session do?** Two or three lines: where the change lands, what holds it (the check or test to extend), and what
    is left out on purpose. <!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.open_decision_sketched -->

## A test that draws a map

17. **Which engine line does it reach that no other drawing does?** With none: a unit test of the placer, an assertion on a map already drawn,
    or `tests/soak/`. What is the smallest map that still proves it?
    <!-- PROCESS: TEST_COST_EARNED.drawing_questioned -->
    <!-- PROCESS: TEST_COST_EARNED.gate_draws_for_coverage -->
    <!-- PROCESS: TESTS_DECIDE_ON_VALUES.cheaper_form_sought -->

## A new map

18. **Which of the ideas offered did the GM choose, and after what talk?** Three to five were offered, with each departure from history named.
    <!-- PROCESS: NEW_MAP_AGREED_THEN_SHOWN.agreement_questioned -->
    <!-- PROCESS: NEW_MAP_AGREED_THEN_SHOWN.talked_through -->
    <!-- PROCESS: NEW_MAP_AGREED_THEN_SHOWN.ideas_offered -->
19. **Which way does the land fall, and which way does the water leave?** Each is settled from the country round it before anything is placed.
    Which course runs across the fall, and why? <!-- PROCESS: WATER_FLOW_SETTLED_FIRST.flow_questioned -->
    <!-- PROCESS: WATER_FLOW_SETTLED_FIRST.settled_first -->
    <!-- PROCESS: WATER_FLOW_SETTLED_FIRST.declared_apart -->
    <!-- PROCESS: WATER_FLOW_SETTLED_FIRST.never_climbs -->
    <!-- PROCESS: WATER_FLOW_SETTLED_FIRST.crossing_explained -->
20. **Which labels are Japanese, and is each a name?** Does each one's kanji pass the triangle, is no road but an Imperial one named, and is
    every term true of the setting? <!-- PROCESS: MAP_LABEL_WORDS.words_questioned -->
    <!-- PROCESS: MAP_LABEL_WORDS.english_nouns -->
    <!-- PROCESS: MAP_LABEL_WORDS.kanji_triangle -->
    <!-- PROCESS: MAP_LABEL_WORDS.odd_reading_explained -->
    <!-- PROCESS: MAP_LABEL_WORDS.failing_entry_mended -->
    <!-- PROCESS: MAP_LABEL_WORDS.imperial_road_named -->
    <!-- PROCESS: MAP_LABEL_WORDS.term_true -->
21. **What did you see when you opened the picture?** Every named thing, every label legible. Then what is the GM told: what changed, what is
    left out, where it departs from history? <!-- PROCESS: NEW_MAP_AGREED_THEN_SHOWN.author_looks_first -->
    <!-- PROCESS: NEW_MAP_AGREED_THEN_SHOWN.changes_told -->

## A kind of map converted, or a tier begun

22. **Which run of seeds passed, and which second run that nobody tuned on?** Give both counts. What does the spec require that a person would
    not know? Is `pool/CONVERSION.md` up to date? <!-- PROCESS: GENERATOR_PROVEN_ON_UNSEEN_SEEDS.conversion_questioned -->
    <!-- PROCESS: GENERATOR_PROVEN_ON_UNSEEN_SEEDS.spec_asks_what_people_know -->
    <!-- PROCESS: GENERATOR_PROVEN_ON_UNSEEN_SEEDS.cohort_not_cases -->
    <!-- PROCESS: GENERATOR_PROVEN_ON_UNSEEN_SEEDS.held_out_passes -->
23. **Which stages does another tier have already?** Each is moved to the shared crate, takes its scale as a parameter and calls no tier. Name
    any that is copied, which is refused here. <!-- PROCESS: TIERS_SHARE_ONE_STAGE.sharing_questioned -->
    <!-- PROCESS: TIERS_SHARE_ONE_STAGE.moved_not_copied -->
    <!-- PROCESS: TIERS_SHARE_ONE_STAGE.assumes_no_tier -->
    <!-- PROCESS: TIERS_SHARE_ONE_STAGE.calls_no_tier -->
    <!-- PROCESS: TIERS_SHARE_ONE_STAGE.moved_when_needed -->

## A place that follows from another

24. **What does the thing's place or bearing follow from?** Name the shape it is computed from as the map is drawn, and what its check measures.
    <!-- PROCESS: PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS.pin_questioned -->
    <!-- PROCESS: PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS.computed_not_pinned -->
    <!-- PROCESS: PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS.check_reads_current -->

## A change to what a map says of the world

25. **What was it really, does the design match that, and what decided it in the world?** Name the finding in the record, not a rule that
    claims it. <!-- PROCESS: GROUNDING_AT_BOTH_ENDS.opening_analysis -->
    <!-- PROCESS: GROUNDING_AT_BOTH_ENDS.finding_not_claim -->
26. **What does the drawn picture show, held against those findings?** Which season, whose field, how many? Look at the picture and not the
    code. <!-- PROCESS: GROUNDING_AT_BOTH_ENDS.picture_checked -->
27. **Whose practice is it, and of what age?** China's for the land, Japan's to settle a doubt; a premodern source for the form.
    <!-- PROCESS: CHINA_FIRST_THEN_JAPAN.china_decides, CHINA_FIRST_THEN_JAPAN.canon_wins -->
    <!-- PROCESS: PREMODERN_FORMS_ONLY.modern_form_dropped, PREMODERN_FORMS_ONLY.own_request_too -->
28. **Which of the five labels does each choice carry, and where is its reason?**
    <!-- PROCESS: RENDERING_DECISION_LABELED.five_classes, RENDERING_DECISION_LABELED.why_beside_rule -->
