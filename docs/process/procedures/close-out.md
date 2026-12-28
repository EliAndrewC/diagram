# The close-out procedure

Load this file when: your task line carries `[procedure: close-out]` (you close out one process-decision conversion another
builder handed in), or you change how a conversion is closed out.

Feature 500 T62 (the GM, `F500/request.md`, "2026-12-22: close-outs their own type of task; the full rollout approved"). A conversion's
`make builder-done` files this task itself (`land_hand_in`'s `hand_in/closing.rs`) and leaves the conversion open to it
(`Leaves open: T50 -> T71`). It stands in the conversion's feature or, where that one is at its task cap, in the last successor
its spec names with room (`-> 504:T3`; with none the hand-in is refused, naming the claim of one). The scheduler offers it to a
light builder as any docs task, a fresh one, never the conversion's. The one hand-in ticks both tasks.

<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task -->

## Opening check

<!-- PROCESS: PROCEDURE_BY_TASK_KIND.close_out_replaces_review -->
<!-- PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first -->
replaces: plan review

Run by `make builder-brief` before the tree is taken; a refusal names what stands in the way.

- The task line names one conversion, `the close-out of <feature> T<n>`, or `the close-out of standalone S<n>`, its box still open.
- No paperwork tree is closing that conversion out already (`paperwork-close-out-<feature>-T<n>`).
  - Pitfall: a close-out started by hand or by a script stands in no pool registry; its tree's name is what shows it.

## Working checklist

<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.order_is_code -->
- Run the saved workflow once, `Workflow({name: "close-out", args: <the args your PROCEDURE line prints>})`, `tree` your own TREE.
  It runs the format rounds, the claims triage and drift, `make procedure-close`, the ledger rows and the figures, staging each
  and committing none (`process-decision-conversion.md`'s Close-out says what each step asks).
  - Pitfall: your dispatches are the workflow's alone; start no agent yourself.
<!-- PROCESS: NO_POLLING.workflow_waited_in_turn -->
- Wait for it inside your turn: `make wait-reply FORM=workflow OUTPUT=<TASKS>/<its Task ID>.output REPLY=<a scratch file>`, again on
  exit 3; REPLY then holds the result. TASKS is `/tmp/claude-<uid>/<slug>/<session id>/tasks`: take the slug and the session id from
  the `Transcript dir` the launch prints, `.../projects/<slug>/<session id>/subagents/...`.
  - Pitfall: a headless session ends at its first final message, so a turn ended to wait for a notice never gets one.
- Read the result. `STOPPED at step <n>`: mend what it names in this tree, then run it again with the args it prints.
  - Pitfall: a stop on `the held tree lacks <n> commit(s)` is mended by the `make builder-done ... ONTO_STAGING=1` it names,
    never by a merge.
  - Pitfall: after `ONTO_STAGING=1`, launch `Workflow({scriptPath: "<TREE>/.claude/workflows/close-out.js", args})`, never by
    `name`: the name runs the copy your session read at its start, not the one the tree now holds.
  - Pitfall: a stop you cannot mend is reported, the tree held; never hand in a close-out that is not `recorded`.
<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed -->
- Change only the decision's directory, the comments citing it and the records the workflow writes.
  - Pitfall: a code fault the drift check finds is a filed task (`make task-add`), never an edit here.

## Close-out

- The record: `make procedure-close`, run by the workflow for the conversion, writes the row for the conversion and for this task.
- The hand-in: `make builder-done T=<this task> F=<feature> MSG="<subject>"`, `Decisions: none` or the list in its body. It names
  the conversion built here and ticks both boxes in its one commit; no `make tick` or `make file-staged`.
