A check that passed is not run again for a change that could hardly alter its answer

- `selected_by_change`: what a change calls for is worked out by a tool from the code it changed. A session does not pick by hand.
- `lint_fix_keeps_tests`: after a fix-up that answers lint or format reds alone, the tests, the coverage and the guard suites that
  passed beside the red stay passed.
- `test_fix_keeps_untouched`: after one that answers a test, a coverage gap or a review's finding of an edge case, a redo, scope or
  prose, they stay passed in the crates the fix does not touch.
- `other_red_keeps_nothing`: a red of any other kind, a build's among them, keeps nothing.
- `partial_rerun`: with `land-tier-checks` at `fixup-partial`, whatever the fix-up's commit cannot reach is not run again, lint
  included.
- `own_attempt_only`: all this holds for the fix-up's own attempt, over the same batch and the same main. Any other attempt runs
  everything.
- `no_green_kept`: a result so kept is not recorded as a pass of the fixed code. The next landing's gate runs it again.

Nothing is refused, so there is no escape.
