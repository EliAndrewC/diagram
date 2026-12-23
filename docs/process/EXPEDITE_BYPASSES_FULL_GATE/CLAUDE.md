A fix the GM calls urgent lands on its own tests, and the full gate runs on `main` afterwards

- `named_expedite`: only a change the GM has called an expedite goes this way. He gave the session of 2026-11-28 leave to call one
  itself, for that day's worst bottleneck and for fixes to the process; that leave ended with the session.
- `own_tests_first`: the tests of the crates it changes are run and green before it is pushed.
- `gate_excused`: on the gated push, a reason excuses the two conditions that ask for a full local `make done`,
  `green-local-since-edit` and `merged-engine-green`. The line printed keeps what was excused. The feature's own completeness and a merge
  conflict are never excused.
- `gate_owed_after`: the full `make done` runs on `main` once the change is there, and what it finds is fixed there.

**Escape**: `EXPEDITE_OK="<reason>"`, two words or more, on the push. It is what opens `gate_excused`; one word opens nothing. No check
holds the other three rules.
