## When the expensive tests run (2026-08-27 and 2026-08-28, 136 T01, 136 T08, 136 T99)

- **Weighed**: the tests run by the session as the GM waits, against a run while the session is idle; then each choice of its shape
  (136's `plan.md`, D1 to D7, and `spec.md`, D8 to D10), which the GM ruled on or accepted at 136 T99. He asked for the idle run in
  136's `gm-request.md`, with the stagger, the longer wait after a suspend and no hold on the merge.
- **Rejected**: for the run, the maps target alone: the GM wanted more than the reference map's tests; the FULL sweep: he keeps it for
  AWS (136 D1). For the stagger, a random draw at each arming: two sessions can still collide (136 D2). After a suspend, credit for
  the awake time before it: the stagger is the point (136 D3). For the herd, the stagger alone: it makes a collision unlikely, not
  impossible; and a queue (136 D4). For the verdict, a push notification: noisy at night (136 D5). For the start, a nightly cron:
  it would run in main or need a clone of its own (136 D6). For a session that ends, a SessionEnd hook: it is not always delivered
  (136 D7). On a prompt, letting the run finish: the session's next gate or push might wait on it (136 D9). A run at every idle
  period whatever changed: one set of results is enough (136 D10).
- **Taken**: `stop_arms`, `wait_staggered`, `suspend_restarts`, `one_runner`, `make_waited_out`, `whole_gate`, `own_record`,
  `once_an_idle`, `unchanged_skipped`, `prompt_ends_it`, `verdict_told`, `main_never`, `gone_session` and `seams_fixture_only`, for
  the reasons `why.md` gives. The code falls short of `unchanged_skipped` as 136 D10 has it in two ways, faults 522 T71 found and
  filed as 523 T68.
- **Reopens**: an idle run that held up a session's own `make` or push, or two idle runs at once.

## The runs switched off, and how much of them (2026-09-06; the GM's ruling, `docs/gm-rulings.md`, 2026-09-07)

- **Weighed**: the runs kept, against switched off; and the machinery deleted, against kept behind a constant. No task made the
  change: commit d4cf5c12fb did, at the GM's direction, and his reason is recorded with feature 207.
- **Rejected**: the runs kept: he wants the tests made cheap first, and not their cost hidden. The deletion: he may turn them on
  again once the tests are long beyond help.
- **Taken**: `arming_off`; the prompt's half left live, so that a timer armed before the switch is cleaned up.
- **Reopens**: the GM raises it; no session proposes it.
- **Measurements**: the idle runs' records, counted for this decision's conversion (522 T71).
  - `2026-12-24T11-44-14Z`: 17 runs from 2026-08-28 to 2026-09-04, all green, so none named a regression; 15 took under 10
    seconds and the longest 1,906. None was skipped or aborted and none met a suspend; one deferred, 4 times. The records do not
    say why a whole gate took so short a time.

## The scope lock retired, the idle run's own name kept (2026-09-05, 185 FR-009)

- **Weighed**: the whole of `idle_context` removed with the lock it relaxed for an idle run (136 D1b), against its relaxing branch
  alone.
- **Rejected**: the whole of it: the gate would then record an idle run as `done`, and an unattended run would begin to grant
  pushes.
- **Taken**: `own_record` stands on `idle_context`; the relaxing of the lock is gone with the lock.
- **Reopens**: a push that stood on a run nobody watched.

## Which tree a session's idle run belongs to (2026-11-27, 451 T441; 2026-12-01, 463 T019)

- **Weighed**: an arming for each tree, against one for the session, wherever it stands.
- **Rejected**: one for each tree: a prompt from either tree must end the arming, and the gate looks for the run's mark in one place
  (451 T441's plan section).
- **Taken**: `coordinator_tree`: first the session's own tree from a linked worktree (451 T441), then, in the develop branch layout,
  the coordinator's tree from any worktree (463 T019).
- **Reopens**: more than one coordinating session at work in one repository.
