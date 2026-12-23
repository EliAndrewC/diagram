A rule of the map is kept by the code that places the thing, asked before it is placed, and nothing is repaired after

- `asked_before`: every rule is one test. The placer that could break it asks it of each candidate and places only what passes.
- `never_repaired`: nothing is placed and then moved, cut, thinned or dropped to make it lawful.
- `one_test_shared`: a check of the finished map calls that same test, on the same measure and margin. A rule written in two
  places is a fault.
- `check_outside_the_run`: that check runs in the cohort and the tests, never while the map is made. Where it fires, the engine is
  at fault.
- `asked_when_final`: the test is asked where the shape is final. A thing changed later is asked again.

**Asked, not refused**, so there is no escape:

- `rule_named_in_plan`: the plan template's "Placed right, never repaired", and question 3 of
  `docs/process/map-work-checklist.md`, ask for the one test of each rule.
