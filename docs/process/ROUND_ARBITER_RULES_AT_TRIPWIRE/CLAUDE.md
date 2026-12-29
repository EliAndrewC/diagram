Past a check's round cap or at a tripwire, the round arbiter's one ruling binds before the next check or gate

**Run by** the check hooks, the review guards, `make done`, `make land`, `make tick`, the lane's runner, the builders' queue, `make
self-assessment-dispute` and `karo-gate arbiter`.

**Tripwires**: each writes a trigger and refuses what it holds, naming `make arbiter-bundle`, until its ruling is recorded by `make
arbiter-ruled`.

- `round_capped`: a check's round on one unit past its kind's cap (2 a unit; a plan review's 2 that blocked in a row, or 4 in all; a spec review's 5) holds that unit's dispatch,
  and so does a plan section put back to a text already judged, at any round. A review check's rounds are counted within a feature, a
  record check's across features.
- `quote_fix_held`: a quote-check footnote flagged in `HOLD_AT` (2) rounds, changed between them, holds its page's next quote-check
  dispatch.
- `reversal_tripped`: an Edit putting back text an earlier Edit replaced, on a page or pop-up under check, or a block one dropped
  coming back (`SIMILAR`, 0.6 of its words), holds the check dispatches of the session or builder that made it.
- `red_gate_held`: a second red `make done` in a row in one tree holds the next `make done` of every tree, and `make land` on an
  engine landing. The landing lane's own runs are outside it.
- `cascade_tripped`: `CASCADE_MIN` (10) or more check dispatches of one tree since the last cascade ruling, more than `CASCADE_RATIO`
  (1) for each line that tree changed, hold the active feature's check dispatches. The map and building reviews count; a refused
  dispatch, which never ran, does not.
- `batch_bar_tripped`: a landing batch with `RUNS` (6, a GUESS) red attempts, or `MINUTES` (90, a GUESS) after the first began, runs
  no more until the ruling is acted on by `make lane-eject` or `make lane-end`.
- `assessment_dispute_capped`: a self-assessment's author and assessor answer each other on one item for `DISPUTE_CAP` (2, a GUESS)
  rounds; an author's third answer is refused.

**The ruling**:

- `owed_trigger_named`: a prompt names the unruled triggers that are the session's to rule and whose work is still open, the 3
  oldest and a count.
- `owed_said_once`: a session is told them once, and again when one is added or ruled or its context was compacted.
- `ruled_in_named_feature`: an ask, its ruling and the fix it orders are filed under the feature its `SUBJECT` or `F=` names, refused
  where that is no feature or the two differ; one naming none, under the active feature, refused where that is closed.
- `ruling_binds`: one ruling a trigger, `continue`, `accept` or `process-fault`, never asked again; the round triggers owed at once
  of one feature and page queue get one, by `BATCH=1`.
- `asked_first`: any other process stop - a cap, a waiver, a stuck choice of route - is `make arbiter-ask SUBJECT= WHY=` before the
  GM. No guard enforces it.
- `fix_held`: a ruling's `tooling_fix` holds the feature's `make tick` until it is handed in (`make builder-done
  ARBITER_FIX="<trigger>"`), `make arbiter-fix-done` or `make arbiter-fix-declined`. While its task is being worked it holds only that
  task's tick, the ruling's task's and the feature's closing.
- `ruling_beside_its_task`: a ruling stands in its task's own file, under `## Rulings` at its end; one on no single task, or on a line
  of a shared `tasks.md`, in `rulings/<subject>.jsonl` of its feature, and one that would take its task's file past the Markdown size bar in
  `rulings/<task>.jsonl`. The `arbiter.jsonl` of a closed feature is read, never written.
- `fix_state_in_tracked_row`: whether a fix is made is its row, beside its ruling, in the tree being judged.
- `work_a_fix_refuses_waits`: a task or lane repair whose hand-in an open fix would refuse is given no builder. The task that builds
  the fix is offered, past the builder count too.

**Escape**: `ARBITER_OK="<reason>"` on `make done` or `make land` or in the check's prompt, only where `round-arbiter` is missing
from the agent list. `asked_first`, `fix_held` and the rules of the lane's batch, the dispute, the filing and the waiting work have
none.
