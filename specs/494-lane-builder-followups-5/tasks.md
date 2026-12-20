# Tasks - feature 494, a further successor claimed by make task-move (489 D9)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t14.md`
- `tasks/02-t15-to-t26.md`
- `tasks/03-t28-to-t43.md`
- `tasks/04-t42.md`
- `tasks/05-t44-to-t56.md`
- `tasks/06-t59-to-t57.md`
- `tasks/07-t60-to-t73.md`
- `tasks/08-t74-to-t75.md`
- `tasks/09-t76-to-t89.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T94 [kind: mechanism/tooling] builders write their tests with the code and run both together, no run of the new tests before the code (the GM, 2026-12-19, request.md "whether running the failing tests before the code earns its compile"; measured: docs/records/measurements/2026-12-19/red-first/results.md, RN-215). Kept in one case: a bug fix whose fault the builder has not seen happen, in a log, a transcript or a run, shows its test failing on the old code first. 100% coverage stays, and a test still states what it would catch. The sites: scripts/container/builder/fix.md, common.md and builder-report-format.md (its RED-FIRST line becomes what was shown red and how, or none), builder_brief.rs SHAPE and STOP POINT lines, the constitution (.specify/memory/constitution.md, its Red-green TDD item and the TDD order line), the plan templates and any check or review that asks for a red-first; one search for every site. Open task lines that end in "Red-first" are read by the new rule, said once in common.md, not edited one by one. The signal-safety rule of 468 T190 stays for the kept case
      research: rendering
- [ ] T96 [bugfix] [kind: mechanism/tooling] a task box that a roll-over moved to a part file is not read as removed: on 2026-12-19 snapshot check-3272 (6795aac553) ran green in 16.3 min and was not promoted, its merge with develop refused as "a finding folded under the box (477 T26) would be lost, the other side removed or ticked it" for 494 T83, whose box stood open on develop with the same folded note in specs/494-lane-builder-followups-5/tasks/09-t76-to-t89.md, where the filing of 494 T95 (a453e7aebc, 15:28:31Z) had rolled it while the snapshot ran (read from both tips; the merge code not read). The tasks merge (land --merge-tasks) looks for a box missing from tasks.md in the part files of the feature before it calls it removed, and carries a folded note to where the box now stands; a box truly ticked or withdrawn is refused as today. A test on each of the three. Falsifier: a green snapshot refused for a box that stands open in a part file
      research: rendering
- [ ] T98 [kind: local/tooling] measure why builders meet the context cap, and what it costs: on 2026-12-19 the first builders of 494 T83, T90 and T41, 489 T47 and repair r644 each ended on it (300,000 tokens) with their task not done, T90 a local task; those of T90, T41 and T47 held 863 to 892 kB of tool output in 87 to 107 results, the largest 25 to 29 kB each (read from their transcripts), and 494 T65 and 495 T35, which finished, 614 and 731 kB. The figures say what fills the context, whether a file read whole where a part would do is most of it, and what a restart costs in time, turns and tokens; then which of these would cut most: the size of what a read returns, the rules and docs a builder is told to read, or the size of the task
      research: rendering
- [ ] T99 [kind: local/tooling] a feature at its 100-task cap is left open and only stops taking tasks (the GM, 2026-12-19, 494 request.md, "a feature at its task cap is left open, not closed"): the cap refusal of make task-add names the successor, or the claim of one, as the route, and no longer ranks closing the feature and moving its open tasks first; what still says close first is brought in line - 489 FR-013, 490 US6, 495 US3 (by spec-cycle), docs/process/audits/feature-task-cap.md and any guidance or owed line that asks for it. make task-move stays for a feature the GM asks to close. A test on the refusal text at the cap, with and without a successor recorded
      research: rendering
