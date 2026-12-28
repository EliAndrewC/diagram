## One document, held by a check (2026-12-07, 479 T32, 479 T33)

- **Weighed**: the account left where it was, spread over the code and the records; a primer for readers outside the project; or one document
  for every reader. The GM's words are in 479 request.md, "Amendment 4: one measurement document (2026-12-07)", where he approved the shape.
- **Rejected**: leaving it spread: the GM held that this served the project's own sessions no better than an outside reader.
- **Rejected**: a primer for outside readers alone: it would serve one of the three readers.
- **Rejected**: the recipe's pattern as the only test of a measurement (479 D29): it misses reports such as `make review-census`, which run
  another subcommand of the gate.
- **Rejected**: the ruled-out targets marked in the Makefile, or listed in a section of the document (479 D29): the Makefile is a guarded file,
  and the check would have to tell that section's `make <target>` from the rest of the document's.
- **Taken**: `one_document`, `report_named`, `module_named`, `others_ruled_out`, `lists_kept_true` and `asked_late`; 47 targets and 38 modules
  were named and 241 targets ruled out when it landed (724468ebce; 479 D29 had counted 240 before). Answers RN-185 with `one_document`.
- **Reopens**: a run past 2 s on the real tree, or one wrong refusal, both GUESSES of `docs/process/audits/measurement-doc.md`.

## Which trees the check judges (2026-12-07, 479 T33)

- **Weighed**: every tree judged; a tree with no document passed; a tree with no measure crate passed; or the hook suites' repositories given
  the files the check reads.
- **Rejected**: every tree judged: it refused the push of every repository the hook suites build, 44 red cases of one suite.
- **Rejected**: a tree with no document passed: the project's own tree would pass with its document lost.
- **Rejected**: the files given to those repositories: each would carry a Makefile, a document, a list and modules for a check it does not test
  (commit 724468ebce).
- **Taken**: `measured_tree_only`. The round arbiter's ruling `ask:lane-479-T33` allowed this or the files given, and the first was taken.
- **Reopens**: the measure crate renamed or merged into another.

## Who is told of it, and what wins over it (2026-12-07, 479 T34, 479 T35)

- **Weighed**: how the process reviewer, not yet built, is to know how a figure was measured (479 D30); and which side is mended where a
  reading finds the document and the code apart (479 D31).
- **Rejected**: the document's text put into each bundle: it would enlarge each with parts the agent does not need.
- **Taken**: `bundles_name_it` and `code_is_right`. Answers RN-185 with `bundles_name_it`.
- **Reopens**: the process reviewer built, which is to be told of the document as those agents are.

## The crates split off the measure crate (2026-12-17, 477 T703; 494 T35, 501 T56)

- **Weighed**: whether the modules moved to a new crate are still asked for, when the measure crate was first cut in two.
- **Rejected**: the one directory read as before: a module of the new crate missing from the document would have passed.
- **Taken**: `module_named` over both crates. 494 T35 and 501 T56 cut them further, and each added its new crates to the list.
- **Reopens**: a crate split off one of these and left out of the list.

## An ident of its own (2026-12-25, 528 T87)

- **Weighed**: which decision owns these rules, which none cited: `MECHANISM_ARRIVES_WITH_AUDIT`, `DOCS_IN_ONE_TREE_BY_KIND`,
  `DISAGREEING_DOCUMENTS_SETTLED`, `GATE_TIME_ATTRIBUTED`, or an ident of its own.
- **Rejected**: `MECHANISM_ARRIVES_WITH_AUDIT`: it asks why a new mechanism exists and what would prove it wrong, one entry a mechanism, and
  a change to those entries would not reopen where measuring is described.
- **Rejected**: `DOCS_IN_ONE_TREE_BY_KIND`: it says in which folder a document stands, not that a subject has only one.
- **Rejected**: `DISAGREEING_DOCUMENTS_SETTLED`: it settles two documents, and `code_is_right` a document and the code.
- **Rejected**: `GATE_TIME_ATTRIBUTED`: it says how a feature's time is booked, one of the measurements the document describes.
- **Taken**: this ident. No behavior of the check changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-48-43Z/` - of 341 make targets 61 are measurements, 278 are ruled out and 2 stood in no set; the document names all 61 and
    all 47 modules; 210 of the 278 ruled-out lines share one reason.
- **Reopens**: a second account of how the work is measured, found standing beside the document.

## The folder pattern dropped (2026-12-25, 503 T60)

- **Weighed**: how `report_named` finds `make callgrind`, whose script moved to `scripts/gates/` when `scripts/measure/` was emptied.
- **Rejected**: the pattern `scripts/measure/` kept: it would match no recipe, and `callgrind` would no longer be asked for.
- **Rejected**: the pattern pointed at `scripts/gates/`: nearly every recipe runs a script there, and few of them measure.
- **Taken**: `report_named` without that pattern, the script entered in `NAMED`.
- **Reopens**: a second measuring script run by a recipe directly.

## What he weighs first, and who reads each run record (2026-12-27, 530 T17)

- **Weighed**: a first attempt; the document gave his words of 2026-11-27, tokens level with throughput, and said of the run records only where
  they stand. His words of 2026-12-19 put time first, tokens second, and turns as far as they move either.
- **Taken**: `one_document` served: his later words stand in part 1 with what they replace, by `DISAGREEING_DOCUMENTS_SETTLED.gm_words_first`, and
  part 2 names the readers of each log. Answers RN-214 with `one_document`. Answers RN-050 with `one_document`.
- **Rejected**: the 1,022 `perf-log` files that nobody reads taken out now: `LOG_ENTRY_IN_ITS_OWN_FILE.never_edited` keeps each record.
- **Reopens**: a change judged by its tokens where it cost time, on this document's word.

## Every crate's modules, by no list (2026-12-28, S72)

- **Weighed**: a further attempt after 479 T33, 477 T703, 494 T35 and 501 T56, not enough because the rule was too loose: it asked for
  the crates on a list kept by hand. `core`, `tree` and `trials`, older than the check, were never on it: 13 modules, 6 of them named nowhere.
- **Rejected**: the three added to the list: the next crate would be missed as these were, with nothing to say so.
- **Rejected**: the three recorded as left out: the document already named 7 of the 13 as the code of its reports.
- **Taken**: `module_named` over the `src/measure/` of every crate of the gate, read from the tree, and the 6 modules named. No list is left to forget.
- **Weighed**: `make note-marks` (S2018), which counts the notes in each state: ruled out, since it lists what is to be worked on.
- **Reopens**: a module in such a directory that measures nothing and helps no measurement.

## How near processor seconds times speed is to the work done (2026-12-28, S2300)

- **Weighed**: a further attempt after 440 and S1435 (`TARGET_TIME_RATCHETED.quick_net_of_load`), not enough because other: both corrected one
  target's time by the host's slowdown, and nothing recorded why the host was slow. The sampler's lines now hold the processor's speed, temperature, power limit and throttled time. Whether a time can be corrected by
  the speed was tried on three fixed commands on three kinds of core: `measurements/2026-12-28/s2300-processor-speed/results.md`.
- **Taken**: `one_document` as it stands: part 3 says in its limits what the product is good for, a compile, and what it is not, waits on memory.
- **Rejected**: a correction built into every report here: a report cannot tell how much of a step waited on memory. S2306 tries it on real steps.
- **Reopens**: S2306 finding that real steps scatter no less with the speed than without it.

## Four targets that landed without a line (2026-12-28, S2018)

- **Weighed**: a further attempt after S162 and S72, not enough because nothing enforced the rule: each cleared the targets of its day,
  and the hand-in does not ask the check. S1493 is to ask it there. `call-cost`, `past-cases`, `speed-aims` and `test-starts` came since.
- **Taken**: `report_named` as it stands: the first three entered in `NAMED`, and all four given a line in part 4.
- **Rejected**: any of them ruled out: each reports a figure of the project's work by its help line.
- **Reopens**: S1493 landed and a target still reaching `develop` unnamed.

## Tokens above time, and no figure alone (2026-12-28, S2622)

- **Weighed**: a further attempt after 530 T17, whose text put time before tokens on the GM's words of 2026-12-19; his words of 2026-12-28 put tokens above
  time, both counting.
- **Taken**: `one_document` served: part 1 gives his latest order and points to `NO_SINGLE_MEASURE_IS_THE_AIM` for why no figure rules alone,
  in place of the reasons it held.
- **Rejected**: the reasons kept in both places: they would drift apart.
- **Reopens**: he weighs them otherwise again.

## Five more targets that landed without a line (2026-12-28, S2706, S2607)

- **Weighed**: a further attempt after S162, S72 and S2018, not enough because nothing enforced the rule: each cleared the targets of its day, and the
  hand-in does not ask the check, which S1493 is to mend. `settled`, `week-usage`, `passed-over`, `pace` and `spec-cycle` had come or changed since.
- **Taken**: `report_named` as it stands: `passed-over` and `pace` entered in `NAMED`, and `settled`, `week-usage` and `passed-over` given a line.
- **Taken**: `others_ruled_out` for `spec-cycle`: it has an amendment written and judged, and prints no figure.
- **Reopens**: S1493 landed and a target still reaching `develop` unnamed.
