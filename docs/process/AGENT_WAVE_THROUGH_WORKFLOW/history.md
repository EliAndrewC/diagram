## How a wave of one type is launched (2026-10-17, 383 T52 and T53)

- **Weighed**: each agent launched by hand, the first alone so that the rest read its cached prefix (383 plan D42), against one
  workflow for the wave (383 `request.md`, "Amendment 7", the GM's words; plan D46, D47).
- **Rejected**: the first alone: it costs one more turn of the main session, about 92k token-equivalents for a context of 917k, to
  save about 3.4k a later launch (383 research R20).
- **Taken**: `wave_through_check_wave`, held by `fourth_launch_refused` with `wave_ok_with_reason` as its way out. The window of 10
  seconds is a design number (plan D46).
- **Reopens**: a hand wave refused in more than 20 of the last 200 landed tasks (10%, a GUESS; a bound, each wave taken as a task
  of its own), as `measurements/results/<run>/commands.sh` counts it; or waves launched by hand found to wake the session no more
  than a workflow does.
- **Measurements**:
  - `measurements/results/2026-12-24T04-49-11Z/`: 4 hand waves refused over the last 200 landed tasks (2%), so the bar stands.
  - 383 research R20, the wakes of a month and a probe workflow of four agents: one notification, the later three starting 1.4 s
    after the first.
  - 383 research R21, 671 hand waves of a month: 803 wakes.

## What a workflow's agents are held to (2026-10-17, 383 T54)

- **Weighed**: a check run in a workflow left to its script, against each unit put through the guards a hand launch meets (383 plan
  D48); and a verify step built from the reply before it, against one declared at the start (383 plan D47).
- **Rejected**: the script left alone: no `Agent` hook fires for a workflow's agents (383 research R20). The step built from a reply:
  its prompt would be made during the run, where nothing is documented as able to refuse a launch.
- **Taken**: `units_guarded`, `defined_type_outside_refused` and `untyped_call_refused`; and a unit's dispatch counted as running for
  30 minutes (`wave_dispatch_waits`).
- **Reopens**: a hook that fires for a workflow's agent and can refuse it.
- **Measurements**: 383 research R20.

## Which types a wave may run (2026-10-17, 383 T55; 2026-12-12, 483 T38)

- **Weighed**: any defined agent, against a list of the recurring checks (383 plan D49).
- **Rejected**: any defined agent: the authorization is for named jobs, and nothing broader without the GM's request (383 FR-044).
- **Taken**: `wave_jobs_authorized`. The GM added `translation-check` (2026-10-26, his words in
  `scripts/container/append-system-prompt.md`) and `process-format` (483 T38, granted 2026-12-12).
- **Reopens**: the GM's word on another type.

## A headless session's fourth launch: refused, or passed (2026-10-18, 390, the arbiter's ruling on `hour:390-money-foundation-research@1`)

- **Weighed**: the fourth launch refused in every session, against passed where the session has no Workflow tool
  (`specs/390-money-foundation-research/gm-review.jsonl`).
- **Rejected**: refused everywhere: it named a route the session did not have.
- **Taken**: `headless_wave_passes`, logged as an escape.
- **Reopens**: a headless session given the Workflow tool.

## How long a wave's dispatch waits for its agent (2026-11-27, 451 T505)

- **Weighed**: an age limit on the wait, against a save only where the booking changed a row (451 T505's line).
- **Taken**: the limit, `WAVE_WAIT_S` at 6 hours, a GUESS (`wave_dispatch_waits`; `docs/process/audits/check-wave-wait.md`).
- **Rejected**: a cheaper reading of the rows in the same work: it saved about 1 ms a hook, not the 5 to 8 expected (451 T506).
- **Reopens**: a wave's agent that returns more than 6 hours after its dispatch, its reply or edits lost.
- **Measurements**: `measurements.jsonl` lines 1 and 2.

## The saved close-out's own agents (2026-12-16, 485 T133, T156, T157)

- **Weighed**: the close-out run through `check-wave`, against a saved workflow allowed its own list of types
  (`docs/process/audits/close-out.md`).
- **Rejected**: `check-wave`: its units are known before the run, and a close-out's prompts are printed during it.
- **Taken**: the exception in `defined_type_outside_refused`, for that file alone. `spec-fidelity` joined its list since a fix round's
  builder has no `Agent` tool inside a workflow (485 T156), and a copy holding the file's exact text passes, since a run is
  resumed from one (485 T157).
- **Reopens**: a check the close-out dispatched that a guard of a hand launch would have refused.

## What the conversion found (2026-12-24, 519 T85)

- **Weighed**: the Workflow guard's rules left without an owner, against taken here, where this decision's old history recorded them
  and `docs/process/AGENT_MODEL_BY_WORK_KIND/why.md` points for them.
- **Taken**: taken here. The repeated-block rule, which the old text also held, stays with `docs/process/AGENT_SHARED_PROMPT_IN_FILE/`
  alone, and the model a script's call names with `docs/process/AGENT_MODEL_BY_WORK_KIND/`. The text stands where the code passes a `WAVE_OK` with no reason of its own (`wave_ok_with_reason`). That
  fault is not filed again: the same one in `AGENT_PREFIX_OK`'s pattern was withdrawn on the GM's word (502 T60).
- **Reopens**: a wave seen to pass on a bare `WAVE_OK`.
