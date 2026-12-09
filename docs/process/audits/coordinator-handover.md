---
kind: adopted
title: the coordinator's handover at a context threshold
for: the coordinating session restarts from a written handover (make coordinator-handover, <git common dir>/l7r-handover/<utc>.md) once its context passes the tiers' knob handover-at, so its every call stops re-reading 400k-590k tokens; the pool-idle Stop rule (rust/guard/src/guards/pool_idle_hooks/handover.rs) holds its Stop until the handover is written, once a session (470 T59)
measured: unmeasured
first-audit: cost per closed task of the coordinating session before and after the first handover - its transcript's input-equivalent cost over a like window (461 FR-010) divided by the tasks landed, the windows cut at l7r-handover/log.jsonl's lines
measurement: the finding that files it, 2026-12-02 (the reviewer notes' fiftieth entry): the session's context stood at 400k-590k tokens, cache reads 87-93% of its input-equivalent cost; no figure yet after a handover. The handover written by a smoke run on 2026-12-02 against the live pool and transcript was 361 lines, 34 KB (about 9k tokens), every section under SECTION_LINES, 615 of the GM's messages left out and the last 30 kept
command: make tiers; make coordinator-handover; make task-time SINCE=<ISO UTC> UNTIL=<ISO UTC>; make rust-test CRATE=rust/gate/crates/measure ONLY="measure::handover::"
falsifier: over like windows, the session's cost per closed task after handovers is no lower than before, or tasks closed per hour fall because the fresh session re-learns what the handover left out (a builder or repair it missed, a direction of the GM's it re-asked)
threshold: a handover kept only where cost per closed task falls at least 20% (GUESS); handover-at moved up or down by the same measurement
cost: each handover is one make run (seven make targets, a few seconds) and a fresh session's first read of about 9k tokens; the GM's /clear and one paste
last-audited: never
cadence-days: 14
covers: handover-at
covers: HANDOVER_AT
covers: DEFAULT_HANDOVER_AT
covers: SECTION_LINES
covers: GM_MESSAGES
covers: MESSAGE_CHARS
covers: FRESH_MARGIN
---

The task line (470 T59): "a handover at a context threshold - make coordinator-handover writes the state a fresh session needs (open
owed items, builders in flight with their briefs, lane batches and repairs, the GM's standing directions) and the session restarts
from it; the threshold a GUESS knob (start 200k), measured by cost per closed task before and after".

Weighed: compaction in place (the harness's own summary) loses the GM's exact words and the lane's state as a summary rewrites them;
the handover keeps each state as its make target prints it and the GM's messages verbatim. SECTION_LINES (150), GM_MESSAGES (30) and
MESSAGE_CHARS (2000) are GUESS bounds that keep the file a few thousand tokens; the smoke run's sections all fit under the first.

FRESH_MARGIN (20k tokens, a GUESS; review f212, lane-161's fix-up r210): a fresh session after `/clear` is handed the latest
handover only while its writer's noted context (`session.json`, its last Stop) stands within this margin of the handover's tokens -
the turn that wrote it ends a few thousand tokens on. The live record that asked for it: session c6fd72d1 handed over at 285k and
worked on to 334k, 49k past, with no newer handover. Falsifier: a handover's own closing Stop measured past 20k beyond its tokens
(the fresh session then handed nothing it should have), or a session that worked on within 20k and left a file that misled.

FIRST AUDIT ATTEMPTED, 2026-12-09 (477 T01, `docs/records/measurements/2026-12-09/477-t01-handover-cost/results.md`): not
measurable. The log holds 2 handovers (207k and 285k, 2026-12-03/04), both of the one session c6fd72d1, with 0 `/clear` restarts:
the GM chose autocompact over the restart, so no window after a handover is a fresh session's. And `handed_over` keys on the
session, so the rule has held no Stop since: 17 compactions past 200k over 5.2 days drew none. The measurement waits on a restart
the rule can ask for again, or the restart half is retired; both filed from that task.
