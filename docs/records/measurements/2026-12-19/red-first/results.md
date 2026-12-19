# What the red-first runs caught (2026-12-19)

Load this file when: you are judging whether a builder runs its new tests before it writes the code.

The measure-reader's report as it gave it, for the GM's question of 2026-12-19 (`specs/494-lane-builder-followups-5/request.md`,
"whether running the failing tests before the code earns its compile"). Its scripts were the session's scratch files.

**Recommendation (one sentence):** In these 12 hours and 7 days, a red-first run before the code told the builder something unexpected in about 1 task in 6, and the one case where the surprise would not have appeared after the code is where the early run earned its keep, so the figures support narrowing the rule (for example, skip it for refactors and for tests that only pin existing behavior) rather than dropping it. The surprise counts rest on a judged classification and on self-reports for most of the 7-day window.

**Counts (60 tasks, window 2026-12-19T01:35Z to 13:35Z; a task takes its most informative run)**

| | A | B1 | B2 | B3 | C | D | total |
|---|---|---|---|---|---|---|---|
| Bug fix (19) | 16 | 1 | 0 | 2 | 0 | 0 | 19 |
| New behavior (14) | 11 | 0 | 1 | 1 | 1 | 0 | 14 |
| No code or no red (27) | - | - | - | - | - | 27 | 27 |

- The brief's `KIND=` is "fix" for nearly every task, so the bug-fix versus new-behavior split is my judgment from each report's STATE line. Treat the split as approximate.
- D (27) is made up of:
  - 15 docs-only tasks;
  - 1 measurement (494 T16);
  - 4 comment, word or rename tasks (490 T81, T86, T92; 496 T21);
  - 6 refactors in 491 that ran the old tests on the new code;
  - 1 task the session did itself (496 T08).
- 491 T08's three wrong new tests failed at the first run after the code. That is evidence for the "would have shown up anyway" column.

**The surprises (all times are 2026-12-19 UTC unless marked)**
- **489 T99, B1, bug fix, 12-18 23:41-23:45.**
  - What happened: the flow case passed on the old code (23:41 run, exit 0). The builder rewrote it, and at 23:45 said "now fails on the old code with the exact message from the incident."
  - Consequence: the test changed. A green first run after the code would have hidden a test that tested nothing.
- **489 T77, B3, bug fix, 01:35-01:36.**
  - What happened: the hand-in was "refused before it reached the behavior," and the builder said "the test hold just lacked its `brief` line, so the code under test isn't involved."
  - Consequence: the fixture changed, and the same failure would have appeared after the code.
- **490 T90, B3, bug fix, 03:44-03:53.** A variable `run` in the new test shadowed a function, so the test did not compile. The builder fixed the test, and the same error would have appeared at the first compile after the code. That run cost 6.7 minutes.
- **494 T61, B3, new behavior.** The report says 1 of 4 reds "failed on its fixture, not on the rule" and a flow fixture was rewritten. The transcript shows the 07:30 red with 4 failures but no narration of the fixture, so this one rests on the report.
- **496 T31, B2 plus two B3 mistakes, new behavior.**
  - What happened: the suite-on-no-roster case passed on the old code because `hookrun.sh` already refused it. Two of the builder's own cases were also mended after the red.
  - Consequence: the case stayed as a pin.
  - Evidence: the report plus the 07:27-07:31 results. The transcript does not show the pass itself.
- **C: 496 T17, new behavior, 01:38-01:43.** The path function was written before the "red-first" run, and its test 4 passed, 1 failed against code that already existed. No surprise.
- **496 T30, mid-fix.** A run with only the directory fix applied (13:02) showed a second, separate defect. It happened after partial code, so I counted it as A.

In the 12-hour window, 5 of 33 coded tasks had a surprise, 1 was C, and 27 were clean. I saw no B1 or B2 that the first post-code run would also have shown, except the T90 and T77 fixtures.

**Cost of the A, B and C runs (32 of 33 tasks; 494 T45 ran a shell suite with no phase spans)**
- Gross was 207 minutes, which is 4.7% of the 4,382 builder minutes in `tasks.tsv` (4.3% if tool builds are excluded):
  - slot wait 96.7;
  - tool build 19.7;
  - compile 89.0;
  - test 1.8.
- Per task, the median is 5.1 minutes and the mean 6.5. The five B tasks total 39.8 minutes.
- Turns: 101 of 2,560 (3.9%), median 3 per task.
- Tokens: 17.4M of 445M (3.9%). Tokens are input plus cache write plus cache read plus output, the weighting `tasks.tsv` uses.
- Net is an estimate of 40 to 136 minutes (0.9% to 3.1%):
  - Low, 40 minutes: only the test run and the compile of the crate under test that the post-code build would repeat.
  - High, 136 minutes: also counts each red's slot wait as saved. A saved wait is plausible only when the queue would be as long again.
  - Tool builds (20 minutes) are not savings.
  - Dependency compiles reused by the next build are not savings.
  - Median net is 0.6 minutes (low) or 3.0 minutes (high).
- Wall minutes overstate blocked time. Builders drafted fixes and plan sections while a red queued (T77, T94, T27).

**Seven days, 12-12 to 12-18 (by file date)**
- 635 reports, 551 with a RED-FIRST section, 475 distinct tasks. This count rests on self-reports.
- Keyword search found about 8 surprises:
  - B2 (premise false or rule already held): 485 T176, 477 T594.
  - B3 (a red caused by the test's own fixture): 490 T72, 490 T69, 489 T60, 477 T619.
  - 489 T68 had two new cases that passed on the old code, which I read as deliberate pins, so I did not count them.
- Confirmed in transcripts:
  - 485 T176: at 12-16 15:42 the builder said the "RED FIRST label is wrong for a test that was green on the old code."
  - 477 T594: at 12-16 04:39 the builder said the refusal "is already tested, so my commit is the ranking pin test" and filed the race. The task changed.
  - 490 T72: the transcript's red results are consistent with the report, but nothing narrates the fixture gap.
  - 490 T69: the fixture reds appear at the first check after the code (12-18 23:09).
  - 489 T60 and 477 T619 are not confirmed, because the builders did not narrate the fixture problems. 477 T619's builder said "red confirmed."
- 477 T535, 485 T123 and 485 T14 are not red-run surprises. The first two refuted the premise by reading a log and ran nothing. 485 T14 is a refactor whose test passed on the old code by design.

**Opposite evidence (tests never seen red that later tested nothing)**
- I searched for none. The "not run red" lists are the population to search, and I did not search them against review findings or later filings.
- So I found no case and cannot say there is none.

**Not determined**
- The A versus C status of 494 T40 and 495 T20 rests on report text and phase codes, not on a read of the write order in the transcript.
- 494 T40's reds come from the first two builders (12-18 20:18-20:27).
- The sequence of source writes inside Python heredocs is inferred from timing and narration.

**How I got each figure**
- Run list and outcomes: `tb12/phase.jsonl` and `phase.pkl`, spans grouped per make invocation (`code`, `only`, `compiled`).
- Cost: painted with the same slot, then compile, then test priority as `engine.py`, plus tool build.
- Per-task red windows: set by hand from the transcript. Scripts are in `/home/agent/.claude/jobs/dee7e504/tmp/rfm/` (`rf_cost2.py` has the windows).
- Builder narration and edit order: builder transcripts under `~/.claude/projects/-diagram--worktrees-b*/`.
- Reports: `/diagram/.git/l7r-reports/`, deduplicated by task.
- Net estimate: for each red window, the next post-code compile of the same crate, capped at the red's own compile.
