## A handover before a restart (2026-12-03, 470 T59)

- **Weighed**: the coordinating session's context past 400,000 tokens, read again on every call: compaction in place, against a file of its
  state written at a set size and a fresh session started from it.
- **Rejected**: compaction alone: its summary rewrites the GM's words and the lane's state (`docs/process/audits/coordinator-handover.md`,
  "Weighed"; 470 T59's line gives the cost of the long context alone).
- **Taken**: the command, with `states_from_targets` and `gm_words_carried`; and a Stop held past a set context, 200,000 tokens, until a
  handover was written.
- **Measurements**: a trial file of 2026-12-02 was 361 lines and 34 KB, about 9,000 tokens, every section under `SECTION_LINES`.
- **Reopens**: the cost of a closed task no lower with the restart than before it, the measure 470 T59 set; or a session past the set context
  that the hold does not stop.

## The restart retired, the file kept (2026-12-09, 477 T269)

- **Weighed**: the hold had gone silent after a session's first handover: 17 compactions past 200,000 tokens drew none. Ask again after
  each compaction, or retire the hold and the file's hand-off to a fresh session.
- **Rejected**: asking again: each would ask for a restart that does not come, the GM having chosen compaction over it on 2026-12-03
  (`specs/503-top-level-tidy/rulings-2026-12-03.md`, "Autocompact chosen over the restart (2026-12-03)").
- **Taken**: `handover_by_hand` and `stop_noted`: the hold, its escape, its setting and the hand-off are gone; the command stays, one of
  the two handovers written until then having been run by hand (`docs/process/COORDINATOR_HANDOVER_NOTE/measurements/2026-12-09/477-t01-handover-cost/results.md`).
- **Reopens**: no handover run by hand over the last 4,000 landed tasks (a GUESS: about 30 days of them, 3,824 task ids in the subjects of
  `develop`'s commits from 2026-11-25 to 2026-12-25; the handover log names no task, so the window is read as those tasks' span), the
  command and the note then retired too; or a session that read one after a compaction and still asked the GM again, or missed a builder or
  a repair the file held.

## An ident of its own (2026-12-25, 528 T16)

- **Weighed**: which decision owns the command and its note, until now recorded in an audit entry alone (finding 01.6 of
  `specs/528-undocumented-process-decisions/findings/ONE_AGENT_PER_JOB.jsonl`; the reasons below are 528 T16's plan section's and the
  rejected idents' cards'): `COORDINATOR_KEPT_AWAKE`,
  `POOL_TREES_KEPT_BUSY`, `COORDINATOR_ONLY_ORCHESTRATES`, `ONE_AGENT_PER_JOB`, or an ident of their own.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it holds a Stop so that something wakes the session; this holds none and wakes nobody.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it shares the guard's file alone, and its card named the note as no rule of its own.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the session may do itself, not what outlives its context.
- **Rejected**: `ONE_AGENT_PER_JOB`, written with this one from the same findings: it refuses a second agent, and nothing here is refused.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-08-00Z/` - 2 handovers written, the last on 2026-12-04; 85 compactions of the two
    coordinating sessions since 2026-12-12 and no handover beside them; the note current.
- **Reopens**: a state or the GM's words lost to a compaction that the file would have held.
