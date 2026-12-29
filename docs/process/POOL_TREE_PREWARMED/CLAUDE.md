A builder's tree had the crates others moved compiled ahead of its builder's first run of the checks

RETIRED 2026-12-23, nothing in its place: no builder's tree is compiled ahead of its builder, and the code was deleted, so nothing fires
today. What moved is taken from the shared
compiler cache, which promotion fills (`RUST_BUILD_SETTINGS.unchanged_from_cache`). The rules as they stood until then:

- `moved_crates_built`: a tree handed out, and one released while it stood idle, had the test builds and then the lint passes of the
  crates moved since it was last warm built in the background. `KARO_PREWARM=0` turned it off; `KARO_PREWARM_LINT=0` left out the lint.
- `coverage_for_fixup`: a fix-up's tree had the moved crates' coverage builds made too, those the gate found red before all else, until
  its builder's first coverage run.
- `spare_slot_only`: a crate was started only while one build slot was free and a second beside it; it never queued for one.
- `build_never_cut`: a run of the checks in the tree, a moved HEAD or 900 s since the pre-warm began ended it before its next crate, and no
  spare slot made it wait there; the crate in flight was finished, its slot held. Two exceptions: `hung_build_killed`, and a critical-path
  build waiting for a slot, which had it killed and asked again.
- `hung_build_killed`: a crate's build that had itself run 900 s was read, then killed, and nothing more was started.
- `fails_nothing`: it exited 0 whatever cargo said, ran one at a time in a tree, a handout's waiting on the tree's lock for the one before
  it, and its time was booked to no task.
- `warm_when_green`: a tree counted as warm at a commit only once every build asked for had ended green; each green build was kept.
