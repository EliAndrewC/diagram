# Hand-ins taken in over a red check (2026-12-27, S1808)

From 2026-12-23 16:00Z to 12-28 04:08Z: `steps.py`, run in `<git common dir>/l7r-events`, then `landed.py`.

| the hand-in | times |
|---|---|
| landed on `staging` | 1,461 |
| in one go, its green confirmed | 1,098 |
| after a stop | 363 |
| - no check run since the stop | 148 |
| - a check run since, no step of it red | 204 |
| - a step of the last check red | 11 |

Of the 11, by their transcripts and reports, the check as a whole ended red in 2: 525 T02, a rule named in full in a history file, and
529 T10, where a kept build of the check lacked a mend and the fault was not the work's. In 8 the red step did not count or was another's,
and the check ended green. For 516 T21, a test step, the transcript does not show how it ended; its report says green.

**What it cost promotion**: nothing found. Promotion ran `builder-steps`, `rust-changed` and `rust-test` alone in those days, never the
checks of documents, and none of the 53 repairs opened (`l7r-lane/repairs.jsonl`) names one of them.

**The 148 that ran no check**: `replay.py` asks process-idents, md-size and comment-form of the landed commit against its parent, by the
tools of 5faa00507d, beside as many hand-ins of one go drawn at random. It was stopped for the machine's load after 192 of 296 commits, all
those landed before 2026-12-26 07:48Z, so the last two days are not in it; spec-lint was not asked.

| | commits | a fault of a document | the hand-in's own archive over its bar |
|---|---|---|---|
| after a stop, no check since | 99 | 1 | 9 |
| in one go | 89 | 3 | 0 |

The 9 are one feature's archived plan sections in 20 minutes of 2026-12-25, which the hand-in writes itself. So the ones that ran no check
land no more faults than the ones whose green was confirmed, and asking them for a run would buy nothing seen here.
