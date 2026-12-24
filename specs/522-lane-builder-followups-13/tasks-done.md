# 522-lane-builder-followups-13 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T01 [kind: local/tooling] [procedure: process-decision-conversion] conversion 41 of the rollout: `FILE_LINE_CAP` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T02 [kind: local/tooling] [procedure: process-decision-conversion] conversion 42 of the rollout: `FINISHED_RUN_REPORTED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T03 [kind: local/tooling] [procedure: process-decision-conversion] conversion 43 of the rollout: `GATE_RUNS_WHOLE_SUITE` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T04 [kind: local/tooling] [procedure: process-decision-conversion] conversion 44 of the rollout: `GATE_TIME_ATTRIBUTED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T05 [kind: local/tooling] [procedure: process-decision-conversion] conversion 45 of the rollout: `GLYPH_CHECK_HOURLY` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T10 [kind: local/tooling] [procedure: process-decision-conversion] conversion 50 of the rollout: `GUARD_CRATE_NOT_DEPENDED_ON` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T11 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T86, the conversion of `CHECKS_DECIDE_THEN_FREEZE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T18 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T87, the conversion of `CONCERN_FITS_EXISTING_IDENT`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T20 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T85, the conversion of `AGENT_WAVE_THROUGH_WORKFLOW`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T23 [kind: local/tooling] rust/guard/shared/check_rounds/src/checks/rounds/tests.rs stands at exactly 1,000 lines, the file-scale bar (rounds.rs beside it 976, handle/tests.rs 980): move its page-freeze tests (an_edit_is_frozen_while_its_checks_run, make_apply_edits_is_read_from_its_reply) into rounds/tests/apply.rs; and weigh asking file-scale in make builder-checks, which passed 519 T86 with the file at 1,002 lines, red only in the correctness tier (check-3802, repair r705) Withdrawn 2026-12-24: done by hand on the GM's expedited route, on develop as 767920c95b (rounds/tests/e2e.rs, the file at 979 lines); asking file-scale in make builder-checks is a builder step, the GM's to approve
      research: rendering
- [x] T26 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T88, the conversion of `CONCERN_NEEDS_OWN_IDENT`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T37 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T92, the conversion of `DOWNLOAD_COPY_MARKED_BY_GM`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T40 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T90, the conversion of `CONTAINER_MISSING_PROGRAM_SUDO`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T41 [detection] [bugfix] [kind: local/tooling] download-copy-hooks misses shell writes that DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes refuses: truncate, dd of=, sed -E -i, perl -pi, cp of two files, rsync, >|, rm, and a redirect named in 519 T92's report (/diagram/.git/l7r-reports/519-T92.md, CANDIDATES) Withdrawn 2026-12-24: the same fault as 522 T89, which history.md of the decision cites
      research: rendering
- [x] T44 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T93, the conversion of `EVERYTHING_RUNS_THROUGH_MAKE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T47 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T01, the conversion of `FILE_LINE_CAP`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T51 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T95, the conversion of `FEATURE_CLOSES_WITH_REPORT`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T61 [kind: local/tooling] [procedure: process-decision-conversion] conversion 53 of the rollout: `HEADLESS_SESSION_RESUMED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T63 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T02, the conversion of `FINISHED_RUN_REPORTED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T73 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T03, the conversion of `GATE_RUNS_WHOLE_SUITE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T76 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T04, the conversion of `GATE_TIME_ATTRIBUTED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
- [x] T77 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T05, the conversion of `GLYPH_CHECK_HOURLY`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
