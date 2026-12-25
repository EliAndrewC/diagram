Main takes a batch only when each Rust crate's own tests run 100% of its lines

- `whole_gate_full`: `make static`'s `rust cover` step fails on any line no test runs, and with it `make done` and a landing batch;
  no escape - test the line or delete it.
- `own_lines_own_tests`: a crate's lines count only as its own tests run them; a function never called counts as unrun.
- `every_crate_owes`: every package under `rust/` owes it from the day it lands, but the two map crates while
  `MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out` holds; no list, no opt-in.
- `nothing_marked_out`: nothing is marked out of the count to reach 100%: dead code is deleted, a hard-to-reach closure lifted out.
  `make static`'s `check coverage-marks` refuses a `cfg` naming `coverage` that leaves out code that is no test.
- `exempt_record`: `docs/settings/coverage-exempt.json` named the Python engine files let off; empty now, it exempts no Rust.
- `older_standard_refused`: a green stamp taken under an older gate standard passes no push.
- `clean_result_stands`: a crate clean already is not run again while what its run reads is the same; `FRESH=1
  REASON="..."` runs it. What a batch's fix-up keeps is `CHECKS_RERUN_ONLY_WHAT_CHANGED`'s.
- `cut_profile_rerun`: a report refused for a cut-short profile, every test green, is run again once.
- `landing_tier_only`: only the landing gate asks coverage; a builder's checks and the promotion to develop do not. A builder
  sent to mend a red coverage there runs `make crate-checks`.
- `direct_route_unasked`: a `[blocking]` change taken straight to main runs none; the next batch's gate does.
- `unrun_message_named`: `make format` and a builder's checks go red on a new assert message on a line of its own, which no passing
  test runs, and print the rewrite.
- `documents_tell_floor`: a test fails where a document a session acts on tells of a floor the gate does not have.
