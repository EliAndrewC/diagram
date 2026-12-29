A test earns its time: the gate draws a map only for what nothing cheaper proves

- `gate_draws_for_coverage`: a gate's test draws a map only for engine lines that no other drawing reaches. What needs no map is a unit
  test of the placer that decides it. A test that draws more belongs to `tests/soak/`, which no ordinary run collects.
- `drawings_shared`: a drawing made for what a test does, and not for lines, is put on a drawing already made where it fits one.
- `widened_on_evidence`: the tests widen again where faulty maps are shown to cost more than the time, as a setting written down.

**Asked, not refused**, so there is no escape:

- `drawing_questioned`: question 17 of `docs/process/map-work-checklist.md` asks it of each new test that draws a map. A read of
  `tests/rolls.py`, the old list of such tests, still says it, though that file is gone.

What any slow test is asked, one that draws a map too: `TESTS_DECIDE_ON_VALUES.cheaper_form_sought` - here one seed and not a sweep.
A make target's time is held by `docs/process/TARGET_TIME_RATCHETED/`.
