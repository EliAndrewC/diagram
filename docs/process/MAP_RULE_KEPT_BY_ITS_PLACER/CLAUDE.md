A rule of the map is kept by the code that places the thing, asked before it is placed, and nothing is repaired after

- `asked_before`: every rule is one test. The placer that could break it asks it of each candidate and places only what passes.
- `never_repaired`: nothing is placed and then moved, cut, thinned or dropped to make it lawful.
- `one_test_shared`: a check of the finished map calls that same test, on the same measure and margin. A rule written in two
  places is a fault.
- `check_outside_the_run`: that check runs in the cohort and the tests, never while the map is made. Where it fires, the engine is
  at fault.
- `asked_when_final`: the test is asked where the shape is final. A thing changed later is asked again.
- `built_once`: a map is built once. A map that fails is not rolled again in the hope of a better one.
- `defect_tests_its_placer`: a defect found on a map first becomes a unit test of the placer, on the input that broke it. A check of
  the finished map is added only where a later stage can undo the placer, or no one placer owns the thing.
- `judgment_to_reviewer`: a defect that geometry can show gets a test, which stays. Only one that needs judgment goes to a reviewer.
- `record_searched_first`: before it is said that a placer guarantees something, the record is searched for a time it was caught out.
- `hand_drawn_checked`: a sheet drawn by hand has no placer, so its finished sheet is checked. When its building type gains a generator,
  its rules move to that generator's tests.

**Asked, not refused**, so there is no escape:

- `rule_named_in_plan`: the plan template's "Placed right, never repaired", and question 3 of
  `docs/process/map-work-checklist.md`, ask for the one test of each rule.
