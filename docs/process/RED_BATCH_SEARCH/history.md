## A red that names no change (2026-12-20, 499 T34)

- **Weighed**: splitting the batch as for any red, or one repair on the whole candidate.
- **Rejected**: splitting: lane-628's red was cargo failing to load the workspace over a file left in a directory with no manifest. It was
  split and run whole again for two hours, and the GM asked for a change of structure (499's `request.md`, 2026-12-20).
- **Taken**: `unnamed_red_not_split`, for the snapshot batch.
- **Reopens**: a red in no unit that one change of the batch had caused.

## Where a batch may be cut (2026-12-20, 499 T35)

- **Weighed**: a cut at any commit; none inside the chain of any change; none inside a repair's chain.
- **Rejected**: any commit: lane-628's first half ended between a repair and the commit that mended it, and spec-lint refused a state no
  change had handed in.
- **Rejected**: every change's chain: over a large batch it left no part but the whole; on lane-628's candidate 236 links covered every cut
  but the whole (499 T35's plan section, measured 2026-12-20).
- **Taken**: `cut_at_chain_ends`.
- **Reopens**: a part refused for a fault of its cut, as between a mender and the commit that mends it.

## Which change of a chain is charged (2026-12-21, 499 T43)

- **Weighed**: the chain's last change, the repair, or a run at each change of the chain.
- **Rejected**: the last: over lane-628's chain it would have ejected 495 T85 for a red the repair r663 laid.
- **Rejected**: a run at each: it runs the states `cut_at_chain_ends` forbids (499 T43's plan section; its task line left both open).
- **Taken**: `chain_red_read_on_repair`, for validation's search alone, as the same plan section settles.
- **Reopens**: a repair ejected so whose red the next search found on another change.

## A suite broken outside its hook (2026-12-21, 499 T04)

- **Weighed**: charging the change the record names, or running the suite by name before it.
- **Rejected**: the record alone: check-3378 ejected 496 T20 for touching a script whose suite a stale list had broken, a list 495 T77's
  close-out wrote.
- **Taken**: `red_suite_run_on_prefix`, for promotion alone, as 499 T04's plan section settles. It has been idle since 2026-12-21, when
  `check-tier-checks` was set to `rust-changed` alone, "hooks reds environmental, held until 501 T01 lands" (commit `5e4e6f5309`).
  501 T01 is ticked; 528 T96 is filed to put the target back.
- **Reopens**: a change ejected for a suite that was red before it.

## The carried batch too (2026-12-21, 499 T48)

- **Weighed**: the snapshot batch's end, one repair of `develop` with nothing ejected, or every change ejected into one repair a feature.
- **Rejected**: the snapshot's end: no repair of `develop` answers a carried batch, so its changes left in would form the next batch, red
  again. 499 T48's task line asked for the snapshot's one-repair end; its plan section departs from it for this reason.
- **Taken**: `unnamed_red_not_split` for a carried batch, inside a split as well.
- **Reopens**: a batch carried to `main` split over a red in no unit.

## An ident of its own (2026-12-25, 528 T37)

- **Weighed**: `FOREIGN_RED_EJECTS_NOTHING`, `EJECTED_COMMITS_ONE_REPAIR`, `HOOK_SUITES_RUN_BY_CHANGE`, or an ident of its own.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it begins where the content at fault is no change's. These rule a red whose cause is not known
  yet, and the search could be cut otherwise with that decision standing.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it rules the repair of a change once ejected, and these which change that is.
- **Rejected**: `HOOK_SUITES_RUN_BY_CHANGE`: it says which suites a change owes. `red_suite_run_on_prefix` adds to them only so that the search
  charges the right change.
- **Taken**: this ident, its rules as the code has them; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-17-10Z/` - before the rules, 85 of 1,020 validation runs were red in no unit, 10 of them lane-628's; since,
    1 of 32, which ended its batch with one repair. No promotion run named a suite and no change was spared.
- **Reopens**: a change ejected by a search and found not to be the cause.

## A line taken out that opens with dashes (2026-12-26, standalone S1205)

- **Weighed**: a further attempt after S129, not enough because a plain bug. S129 gave every reader of a diff one parser that goes by each
  hunk's own line counts, and missed the one that finds the commits of a repair's chain. That one took a removed line opening `-- ` for the next
  file's name and lost the file's later hunks, so a commit that rewrote the repair's lines could be left out of its chain.
- **Taken**: S129's parser there too, for `cut_at_chain_ends`; the rule's words stand. Read in the code and shown by a test, not seen in a batch.
- **Reopens**: a commit that rewrote a repair's line found outside its chain.

## A red already met in the search (2026-12-27, standalone S2081)

- **Weighed**: a further attempt after 499 T36 and S2032, not enough because the rule was too loose: the one (`EXPENSIVE_RUN_NOT_REPEATED`) holds a
  batch of validation's whose content has not moved, the other (`RED_CHARGED_TO_ITS_CAUSE`) holds snapshots while a red stands on the tip, and neither
  reaches the parts of a search. The cause: each attempt knows a red by the whole of what was run, a batch or a snapshot,
  and not by the inputs of the crates that failed, so the
  same red under any other whole is run for again.
- **Weighed**: 477 T500 (`LANE_CARRIED_PAST_A_STICK`) turned down running one red cut of validation's again, under the same cause.
- **Weighed**: commit `fa15c41618` had the search take the answer of the very same tree, and left aside one that differs only where the red does not look.
- **Weighed**: a red kept by the Rust checks beside their greens, for every run; or the search alone taking it.
- **Rejected**: kept for every run: `CHECK_OUTLIVES_ITS_CALL` turned a kept red down, since it could outlive its mending, and
  `RED_CHARGED_TO_ITS_CAUSE.asked_afresh` wants the machine asked again. In one search nothing is mended between two parts.
- **Rejected**: the linking alone spared: 15 programs, 2.9 minutes, where the runs around them took 19.
- **Taken**: `red_stands_where_crates_unmoved`.
- **Measurements**: `measurements/2026-12-27/standalone-s2081-red-stands/results.md` - of 18 parts run in 7 searches it answers 6, all red when run, 19 of
  72 minutes.
- **Reopens**: a change ejected by a search that took a red so and found not to be the cause.
