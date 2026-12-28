## 2026-09-12: a script before the round (236 T16)

- **Weighed**: leaving what the reviews kept finding to more care, or a lint for it. The session offered six fixes after a 201-minute
  session, this the fifth, and the GM asked for all six (236 request.md).
- **Taken**: the lint, with four checks: `figure_pointed`, `withdrawn_gone`, `requirements_matched` and `task_ids_defined`, run where
  `run_before_round` says, for the cost `why.md` opens with. The places it ran were then two, the static checks and the push. The checks
  that need a task list pass a spec without one (236 FR-010a).
- **Rejected**: banning a withdrawn bare number. It fires on correct work: feature 234's spec narrates its withdrawn figures in at least
  six places (236 research.md R5).
- **Reopens**: a check loosened because it refused correct text.

## 2026-09-12: the whole tree scanned (236 T28)

- **Weighed**: a scan of `specs/` alone, its limit recorded, or of the whole tree. All five places where feature 234's withdrawn
  measurement survived were outside `specs/` (236 research.md R5).
- **Taken**: the whole tree, the GM's ruling on the recorded limit (236 request.md, 2026-09-13), under `withdrawn_gone`. The marker must
  open a line from here on (236 FR-010d).
- **Rejected**: holding nothing out. A frozen corpus of commands that ran would then be a standing failure, and mending it would falsify
  the record (236 spec D5).
- **Reopens**: a verbatim record named as still standing.

## 2026-09-13: a figure is derived, not typed (239 T09, T11)

- **Weighed**: a reviewer that works out each figure again, or one that is handed the record and the command. Ten of twenty findings had been
  arithmetic, and in four of five rounds the reviewer rebuilt a harness to check numbers (239 spec D3).
- **Taken**: the record, the GM's own suggestion (239 request.md): `figure_keyed`, `unkeyed_not_reviewable` and `figures_rerun`. A
  one-shot observation stays legal with its date and method (239 spec D2).
- **Rejected**: a section that says in prose that it narrates. It has no mark a script can decide, and any section could opt out by one sentence (239 FR-009c).
- **Rejected**: a count over a moving window as a one-shot observation. Every disputed figure of the incident was one, and a frozen
  corpus makes it repeatable (239 spec D2).
- **Reopens**: a reviewer passing a wrong figure because it was recorded.

## 2026-09-13: no cutoff for old specs (239 T17)

- **Weighed**: `figure_keyed` over features from 239 on and only beside a `tasks.md`, as first shipped, or over every spec touched.
- **Taken**: every spec touched, for the reason `why.md` gives under `figure_keyed`. The GM accepted the cost to old specs, 134 of
  156 of which would owe keys or labels on their next edit (239 request.md).
- **Rejected**: the two conditions, each ruled not legitimate by an independent check. The cutoff let new work dodge the rule by amending an old
  feature; the `tasks.md` condition turned the check off in the rounds where figures reach a reviewer (239 plan P2).
- **Rejected**: opting in by having a `measurements.json`, which a new spec could dodge, and a ledger of every old figure, hundreds of entries (239 plan P2).
- **Reopens**: the GM's word that old specs are edited often.

## 2026-10-01: a landed spec judged on what is added (301 T17)

- **Weighed**: three ways to mend the links of 38 landed specs, 14 of which fail rules added after they landed, with about 250 findings: narrow
  the lint, leave the specs as written, or bring the 14 to today's rules (301 request.md, the twelfth message).
- **Taken**: the lint narrowed, the GM's choice: `landed_spec_delta`.
- **Rejected**: updating the 14, since none of the findings was about the links; and leaving the specs as written, for which no source gives a reason.
- **Reopens**: a fault that landed unseen because it was counted as the base's.

## 2026-10-08: `make quick` runs it too (feature 328, commit `551c4969c9`)

- **Weighed**: the lint in the static checks and at the push alone, or in `make quick` beside them. A spec finding of 328's third batch had
  just been met only at the gate's static checks.
- **Taken**: `make quick` too, as the file-scale check runs there, at 0.16 s: `run_before_round`.
- **Reopens**: `make quick` past its time target because of this lint.

## 2026-11-15: the archived tasks read with the open ones (449 T142, 451 T537, 477 T330)

- **Weighed**: `task_ids_defined` over `tasks.md` alone once ticked tasks moved out of it, or over every file a feature's tasks stand in.
- **Taken**: every file, for the reason `why.md` gives: `tasks-done.md` first, then the parts of a split archive, then the
  parts of an open list that rolled over.
- **Reopens**: a further place for a feature's tasks.

## 2026-11-19: a figure whose harness is gone (449 T210)

- **Weighed**: rebuilding a retired spec harness so that `make figures` could still run its seven measurements, or retiring it. A port
  would have had to be rebuilt to the engine's own plan, and retiring was the easier route left open.
- **Taken**: the harness retired, `figures_rerun` listing those figures as not measured and never running them.
- **Reopens**: a listed figure that a live decision rests on.

## 2026-11-27: one feature judged where its plan is written (451 T527)

- **Weighed**: `make plan-delta` linting `plan.md` alone, as built, or it and `make decide` linting every changed file of the feature. Four landings had been refused on 2026-11-27
  for what no earlier check had said, three `research.md` figures among them.
- **Taken**: `make decide` and `make plan-delta` ask it over every changed file of the feature they name, under `run_before_round`.
- **Reopens**: a spec finding first met at the push.

## 2026-11-27: the base a hand-in names (461 T37)

- **Weighed**: at a hand-in, comparing with main, or with the base the hand-in names.
- **Taken**: the named base, for the reason `why.md` gives under `landed_spec_delta`.
- **Reopens**: a hand-in refused for a finding that is not its own.

## 2026-11-28: a label covers its clause (461 T121, T175)

- **Weighed**: a label read over its paragraph, as built, or over its sentence or clause. `why.md` gives the reason under
  `figure_keyed`.
- **Taken**: the clause, under `figure_keyed`: the round label first (461 T121), then the one-shot label (461 T175).
- **Reopens**: a labeled figure refused because its label stands in the next clause.

## 2026-12-01: the whole of a touched file (462 T629)

- **Weighed**: for a builder, the findings its work adds to its own base, or every finding in the files it touches. Two tasks handed in 14 unlabeled
  figures between them, each stalling a batch.
- **Taken**: the whole file, less what main holds: `touched_files_whole`.
- **Taken**: `BUILDER_SPEC_LINT=0` beside it, in the form of the knobs next to it (commit `ea8c3a0501`); no source says what case it is for.
- **Rejected**: setting aside what the builder's base holds. That base may already hold another builder's fault, which the comparison
  hides and the push then refuses.
- **Reopens**: a builder refused for a fault main already holds.

## 2026-12-20: how the decision is measured (495 T77)

- **Weighed**: counting the lint's own refusals, or the reviews returned for a bare figure beside them. The refusals say what it caught, never what it missed.
- **Taken**: both. The second count is an upper bound: the ledger's rows do not say which returns were for a figure, and it holds plan reviews too.
- **Reopens**: a ledger that records why a review was returned.
- **Measurements**:
  - 2026-12-20T10-24-00Z: 1,341 refusals in 40,328 logged runs since 2026-10-20, on 37 days; 92 reviews returned as not reviewable in
    the whole ledger. The lint still fires. How many refusals repeat one fault is not known.

## 2026-12-20: four checks with no owner (495 T77)

- **Weighed**: naming as rules here the lint's checks for a task id taken twice, a plan section standing twice, a missing archive file and an
  unread wait, or leaving them for a ruling. They judge a feature's working files, not what a spec review would find.
- **Taken**: left unnamed, their code cited `PROCESS: GUESS`, until 495 T78 says whose they are. A citation of this decision would say it
  rules them (495 T83).
- **Reopens**: 495 T78's ruling. 495 T79 is the known fault `why.md` gives under `withdrawn_gone`.

## Where the code and the text disagreed at the close-out (495 T77, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `spec_lint.rs` (495 T86): `at_base` linted the base's copy of the spec directory but had `check_withdrawn` scan the current tree.
- **Taken**: the text stands. The code followed in 495 T82 (`87738cd184`), so 495 T86, filed for it, was withdrawn as already built.
- **Rejected**: the text brought to the code: it would accept what the fault did: a wrong write passed - where a landed research.md already held the `WITHDRAWN:` marker, a change that touched that spec and put the withdrawn text back, in its spec.md or anywhere in the tree.
- **Reopens**: withdrawn text that already stood on main refused as the change's own, once the base is scanned as it stood there.

## 2026-12-23: the hand-in confirms a builder's lint and asks none itself (516 T01)

- **Weighed**: the lint asked again at the hand-in, as `touched_files_whole` said, or the green of `make builder-checks` confirmed there. The
  first passes, this lint among their checks, took 1,371 minutes over 796 hand-ins in four days (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t01-hand-in-steps/results.md`).
- **Taken**: the green confirmed, for exactly the files handed in, and a hand-in without one refused: the GM's ruling
  (516 `request.md`). The push still lints.
- **Rejected**: the lint left out of the hand-in with nothing confirmed. A plan section written after the checks would reach `staging` unread.
- **Reopens**: a finding on `staging` in a file whose builder's checks were green.

## 2026-12-24: the base set aside is `develop`'s (commit `8f44fde02c`, which names no task)

- **Weighed**: main's findings set aside in a file a builder touches, or `develop`'s.
- **Taken**: `develop`'s, under `touched_files_whole` and `landed_spec_delta`, with every other check of the gate; the reason is
  `docs/process/WORK_COMPARED_WITH_DEVELOP/`'s, `base_from_helper`. No source weighs it for this lint alone.
- **Reopens**: a builder refused for a finding `develop` already holds.

## 2026-12-25: the unowned checks placed (528 T42)

- **Weighed**: taking the lint's checks of a feature's working files as rules here, or giving them to the decisions whose reasons they carry.
- **Taken**: the damaged files go to `SPEC_WORKING_FILES_WHOLE` and the unread wait to `POOL_TREES_KEPT_BUSY`; this decision keeps when the
  lint runs and what it sets aside, for their checks as for its own.
- **Rejected**: rules here: those files are damaged by merges and hand edits at any time, not found by a spec review.
- **Reopens**: a check of the lint that no decision's card holds.

## 2026-12-25: a moved feature is judged against the folder it left (498 T40)

- **Weighed**: how `landed_spec_delta` finds a feature at the base once it changes its folder. The base was asked for the new path and held
  nothing there, so the feature was judged whole: 3,725 lines of findings on a scratch clone after `make specs-move`, observed 2026-12-25,
  method: `check spec-lint --delta` on that clone (498 T12's report).
- **Taken**: the feature found at the base by its name, and the base's copy laid at the new path, so both runs name a file alike.
- **Rejected**: git's own pairing of renamed files. It pairs no edited file once a change passes `diff.renameLimit`, as this one does.
- **Reopens**: a finding a change did not add, refused in a feature that moved.

## A split spec is linted whole (2026-12-25, S1762)

- **Weighed**: which text of a part, a file in the spec's `spec/` folder, `figure_pointed`, `figure_keyed` and `requirements_matched` read. They
  read `spec.md` alone, so a fault in a part passed unseen.
- **Taken**: the sections they read in `spec.md`, and any stretch of a part that defines a requirement or a criterion, since a part may put
  its requirements straight under its title. Requirements and criteria are matched over all the files as one spec.
- **Rejected**: every line of a part. A user story or a reason in a part would be refused for a figure that passes in `spec.md`.
- **Reopens**: a figure in a part that passes though it would be refused in `spec.md`, or the reverse.

## A feature is known by its tasks (2026-12-26, S1536)

- **Weighed**: a first look at it: the checks that ask for a `tasks.md` as they stood, or asking for a task. An open feature has no `tasks.md`
  since that day (`TASK_IS_ITS_OWN_FILE.no_list_in_open`), so as they stood they would have passed every open feature unread.
- **Taken**: `figure_pointed`, `requirements_matched` and `task_ids_defined` ask for a task: a file in `tasks/`, or an older feature's list.
- **Reopens**: a feature with tasks whose spec the lint passed unread.

## 2026-12-28: the logs held out where they stand (S1023)

- **Weighed**: how `withdrawn_gone` knows a log. It held out `dev/*-log/`, of which git tracks nothing since the logs moved, so a withdrawn
  text quoted in a log would be refused, the fault `why.md` had named as known.
- **Taken**: the logs' folder by the constant every writer of a log reads, `l7r_text::logs_dir::DIR`, so a later move carries the scan with it.
- **Rejected**: the new path written out beside the old one: the next move would leave it behind again.
- **Reopens**: a finding of the check that names a log, or a verbatim record kept outside that folder and the hook fixtures.

## 2026-12-28: the lint leaves the builders (S2274)

- **Weighed**: a further attempt after 462 T629, not enough because other: it stopped a batch from stalling on a figure and no one weighed what
  each builder paid for it. The lint kept in `make builder-checks`, or asked by validation alone.
- **Taken**: validation alone, and `touched_files_whole` goes with its `--touched` and `BUILDER_SPEC_LINT`: `make static` already asked the
  lint of the batch, and one fix-up now mends what once stopped it. 3 red runs in five days, 69.9 minutes of runs in the same days.
- **Rejected**: kept: a figure with no label breaks nothing on `develop` for the others.
- **Reopens**: validation's fix-up unable to label a figure, its writer's method lost, three times in a month (a GUESS).
