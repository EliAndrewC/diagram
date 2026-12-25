Every agent launched by hand can wake the main session when it finishes, and each wake reads the session's whole context again.
A workflow staggers its launches by itself and wakes the session once. In the month to 2026-10-17, 5,544 turns were started by a
task's notification, re-reading a median of 405k tokens. Those are all notifications, background commands included: the 671 waves
launched by hand in that month caused 803 wakes, 1.2 a wave, since a notice that arrives while the session is busy starts no
turn. So the saving is about 0.2 wakes a wave, real but small.

- **`wave_through_check_wave`: four, because that is where the recommendation the GM adopted put it.** No measurement separates
  four from three. The saved workflow names the type on every call, so an agent loads its own small file (about 6k tokens at its
  first request) and not the default subagent's 35k (a probe of 2026-10-17,
  `specs/383-tooling-caches-and-hourly-step-back/research.md`, R20 and R21). It covers agents of one type: a batch
  of mixed types is no wave, and no source explains that boundary.
- **`fourth_launch_refused`: a burst is what a wave looks like to a hook.** The guard sees one launch at a time, so it counts those
  of the type that passed in the last 10 seconds. It counts by the session's id, which a subagent's call carries too, so a
  subagent's launches count with its session's and another session's do not; no source explains that boundary. The window is a
  design number with no measurement, meant to be moved. A wave launched more slowly passes unseen. The model is not compared, since
  the wake is the same whatever model the agent ran on. A wave's unit is left out of the count because the workflow launches it, not
  a hand. The code falls short in one way, a fault: it does count such units. It never refuses one as a fourth, but it records each
  that passes under the session's id, so a hand launch of that type within 10 seconds of a run of three or more units, or of a run
  refused after three units were recorded, is refused.
- **`wave_ok_with_reason`: for a batch whose launches must go together by hand**, such as a seeded measurement, or a type that is no
  wave job and must not wait for a second message. The floor of its reason is `docs/process/GUARD_ESCAPE_STATES_REASON/`'s,
  which says where the code falls short of it. The guard records no use of it, so how often it is taken cannot be counted. The code
  falls short in one way more, a fault: its pattern crosses line ends, so a bare token, or a one-word reason, followed by more text
  passes.
- **`headless_wave_passes`: it has no other route.** A headless session has no Workflow tool, and a workflow in the background would
  outlive it. Its agents return inside its own turn, so none of them wakes it.
- **`wave_jobs_authorized`: Claude Code's default prompt tells a session to call Workflow only at the user's request, and it outranks
  `CLAUDE.md`.** So the appended system prompt gives the GM's authorization, and it is narrow: named recurring checks, no fleets
  of general-purpose agents and no new kind of fan-out without his request. `spec-fidelity` is not among them, because the guard
  of its rounds rewrites the prompt, which a workflow cannot carry. The Workflow guard holds the same list, and a test fails when the
  two differ.
- **`units_guarded`: no `Agent` hook fires for an agent a workflow launches.** Without this rule a check run in a wave would skip its
  bundle, its round cap and every other guard a hand launch meets. The run's start is the one point where it can be refused, so
  every prompt must be known there: a verify step is declared with its unit, and the reply before it is added as data. The
  whole run is refused, not the one unit, because the hook answers for one call; the dispatches already recorded for the run are
  dropped, so none of them holds a page.
- **`defined_type_outside_refused`: a script's prompts may be built as it runs, where no guard can read them.** It covers every
  agent with a file in `.claude/agents/`, not only the types an `Agent` guard checks; no source explains that boundary. A type
  computed at run time is refused for the same reason, and so is `check-wave` called from inside a script. The saved `close-out`
  workflow is let through because its prompts name bundles printed during the run; the stopping rule and the caps are conditions of
  its own script. It is known by its name, its file or a file holding its exact text, which a resumed run uses. `spec-fidelity` is
  on its list since a fix round's builder has no `Agent` tool inside a workflow. `builder` passes in any script because it is the
  one defined type with no check guards (bundle, owed, round caps) that a script would skip; its model is
  `docs/process/AGENT_MODEL_BY_WORK_KIND/`'s `scripts_held_alike`, and its brief `docs/process/BUILDER_BRIEF_FROM_TOOLING/`'s.
- **`untyped_call_refused`: the default subagent loads every `CLAUDE.md` and every tool**, about 35k tokens written at its first request
  (the probe named under `wave_through_check_wave`).
  The escape is for a stage no agent file fits. Such a stage only reads, because nobody measured which model the default
  subagent runs on; the model it must name is `docs/process/AGENT_MODEL_BY_WORK_KIND/`'s `scripts_held_alike`.
  Its reason's floor is `wave_ok_with_reason`'s. The code falls short in one way more, a fault: the pattern of `GP_OK` crosses line
  ends, so a bare token, or a one-word reason, followed by more text passes, and an untyped stage can run with no reason stated.
- **`wave_dispatch_waits`: a wave's agent starts late and is known only when it ends.** A long wave queues behind the workflow's cap
  on agents at once, so its dispatch counts as running for 30 minutes and the page it checks stays frozen meanwhile; still unseen
  after that, it no longer holds the page. No launch hook names a wave's agent, so it is paired with its dispatch by its prompt when
  it stops. Six hours is that queue plus the longest wave agent's run, 585 s of 362 (measured 2026-11-27), many times over; no
  measurement chose the figure. Without a bound, 14 dispatches that never got a reply made every agent's stop rewrite the whole
  check state, 89.6 ms of CPU where 14.1 would do. Past it the dispatch stays as it was, and a later reply counts no round and
  records no edits.
