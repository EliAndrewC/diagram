---
kind: adopted
title: the coordinator's handover file, written by hand (its restart half retired)
for: make coordinator-handover writes the coordinating session's state (<git common dir>/l7r-handover/<utc>.md) when the session or the GM asks for it - a record read after a compaction where the summary lost a state or the GM's words; every coordinator Stop notes its session and transcript for the command (rust/guard/builders/src/guards/pool_idle_hooks/handover.rs). The Stop hold past handover-at and the /clear hand-off that 470 T59 and T87 built are retired (477 T269)
measured: 2026-12-09
first-audit: the hand-run handovers over the span of the last 4,000 landed tasks (l7r-handover/log.jsonl's lines), and for each whether a session read it after a compaction
measurement: 477 T01 (docs/process/COORDINATOR_HANDOVER_NOTE/measurements/2026-12-09/477-t01-handover-cost/results.md): 2 handovers (2026-12-03 at 207k, held by the rule; 2026-12-04 at 285k, run by hand), 0 /clear restarts, and 17 compactions past 200k since the last handover with 0 holds - the GM chose autocompact over the restart, so the restart half never ran. The handover written by a smoke run on 2026-12-02 was 361 lines, 34 KB (about 9k tokens), every section under SECTION_LINES, 615 of the GM's messages left out and the last 30 kept
command: make coordinator-handover; jq -c '{utc,session,tokens}' <git common dir>/l7r-handover/log.jsonl; make rust-test CRATE=rust/gate/crates/measure_session ONLY="measure::handover::"
falsifier: no handover run by hand over the last 4,000 landed tasks (a GUESS, about 30 days of them; the command and the Stop's note then retired too), or a session that read one after a compaction re-asked the GM or missed a builder or repair the file held
threshold: kept while at least one hand-run handover over the last 4,000 landed tasks is read after a compaction (GUESS)
cost: each handover is one make run (seven make targets, a few seconds) and a read of about 9k tokens; each coordinator Stop writes one small session.json
last-audited: 2026-12-09
cadence-days: 30
covers: SECTION_LINES
covers: GM_MESSAGES
covers: MESSAGE_CHARS
---
<!-- PROCESS: COORDINATOR_HANDOVER_NOTE.handover_by_hand -->

The task line (470 T59): "a handover at a context threshold - make coordinator-handover writes the state a fresh session needs (open
owed items, builders in flight with their briefs, lane batches and repairs, the GM's standing directions) and the session restarts
from it; the threshold a GUESS knob (start 200k), measured by cost per closed task before and after".

Weighed: compaction in place (the harness's own summary) loses the GM's exact words and the lane's state as a summary rewrites them;
the handover keeps each state as its make target prints it and the GM's messages verbatim. SECTION_LINES (150), GM_MESSAGES (30) and
MESSAGE_CHARS (2000) are GUESS bounds that keep the file a few thousand tokens; the smoke run's sections all fit under the first.

FIRST AUDIT ATTEMPTED, 2026-12-09 (477 T01, `docs/process/COORDINATOR_HANDOVER_NOTE/measurements/2026-12-09/477-t01-handover-cost/results.md`): not
measurable. The log holds 2 handovers (207k and 285k, 2026-12-03/04), both of the one session c6fd72d1, with 0 `/clear` restarts:
the GM chose autocompact over the restart, so no window after a handover is a fresh session's. And `handed_over` keyed on the
session, so the rule held no Stop after it: 17 compactions past 200k over 5.2 days drew none.

THE RESTART HALF RETIRED, 2026-12-09 (477 T269; the session's decision on T269's fork, re-arm per compaction or retire): the GM
chose autocompact (`F503/rulings-2026-12-03.md`, "Autocompact chosen over the restart (2026-12-03)"), so the coordinating session
never `/clear`s and no restart after a handover can happen; re-arming the hold per compaction would ask for a handover after every
compaction past 200k and for a `/clear` that does not come. Retired with it: the Stop hold past `handover-at` and its escape
`HANDOVER_OK`, the knob `handover-at` (`HANDOVER_AT`, `DEFAULT_HANDOVER_AT`), the `SessionStart` hand-off after `/clear` (470 T87)
and its staleness margin `FRESH_MARGIN` (review f212). Kept, as serving an autocompacting session: `make coordinator-handover`, run
by hand (the 2026-12-04 handover was), its file a record that outlives a compaction's summary, and the coordinator Stop's note of
its transcript, which the command reads. 470 T59's first audit (cost per closed task before and after a restart, 477 T270) closed
moot with it.
