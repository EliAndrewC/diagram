## How a wave of one type is launched (2026-10-17, 383 T52 and T53)

- **Weighed**: each agent launched by hand, the first alone so that the rest read its cached prefix (383 plan D42), against one
  workflow for the wave (383 `request.md`, "Amendment 7", the GM's words; plan D46, D47).
- **Rejected**: the first alone: it costs one more turn of the main session, about 92k token-equivalents for a context of 917k, to
  save about 3.4k a later launch (383 research R20).
- **Taken**: `wave_through_check_wave`, held by `fourth_launch_refused` with `wave_ok_with_reason` as its way out. The window of 10
  seconds is a design number (plan D46). Answers RN-004 with `wave_through_check_wave`.
- **Reopens**: a hand wave refused in more than 20 of the last 200 landed tasks (10%, a GUESS; a bound, each wave taken as a task
  of its own), as `measurements/results/<run>/commands.sh` counts it; or waves launched by hand found to wake the session no more
  than a workflow does.
- **Measurements**:
  - `measurements/results/2026-12-24T04-49-11Z/`: 4 hand waves refused over the last 200 landed tasks (2%), so the bar stands.
  - 383 research R20, the wakes of a month and a probe workflow of four agents: one notification, the later three starting 1.4 s
    after the first.
  - 383 research R21, the wakes that hand waves caused in a month.

## What a workflow's agents are held to (2026-10-17, 383 T54)

- **Weighed**: a check run in a workflow left to its script, against each unit put through the guards a hand launch meets (383 plan
  D48); and a verify step built from the reply before it, against one declared at the start (383 plan D47).
- **Rejected**: the script left alone: no `Agent` hook fires for a workflow's agents (383 research R20). The step built from a reply:
  its prompt would be made during the run, where nothing is documented as able to refuse a launch.
- **Taken**: `units_guarded`, `defined_type_outside_refused` and `untyped_call_refused`; and a unit's dispatch counted as running for
  30 minutes (`wave_dispatch_waits`). Plan D48 listed only the types the `Agent` guards cover; as built the same day,
  `defined_type_outside_refused` took every agent with a file in `.claude/agents/` (commit `3fddff1d15`). Why it went past the
  plan's list is unexplained.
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

## What an untyped stage may do (2026-11-24, 451 T217)

- **Weighed**: a stage passed by `GP_OK` free to judge or build on the session's model, by the `SESSION_MODEL:` line, against one
  that may only read, on a named reading model.
- **Rejected**: free to judge: the `SESSION_MODEL:` line passes only on a type measured to inherit the session's model, and an
  untyped call was not among those probed.
- **Taken**: the escape in `untyped_call_refused` for a stage that only reads. One that judges names `agentType: "general-purpose"`.
- **Reopens**: a probe showing that an untyped call runs on the session's model.

## How long a wave's dispatch waits for its agent (2026-11-27, 451 T505)

- **Weighed**: an age limit on the wait, against a save only where the booking changed a row (451 T505's line).
- **Taken**: the limit, `WAVE_WAIT_S` at 6 hours, a GUESS (`wave_dispatch_waits`; `docs/process/audits/check-wave-wait.md`).
- **Rejected**: a save only where the booking changed a row: it must parse the whole state to compare, the 55 ms clone and compare
  that 451 T387 had replaced, where the age lets a stop that concerns nothing parse no row (451 T505's plan section).
- **Reopens**: a wave's agent that returns more than 6 hours after its dispatch, its reply or edits lost.
- **Measurements**: `measurements.jsonl` lines 1 and 2.

## A script's own `builder` (2026-12-04, 470 T116)

- **Weighed**: `builder` refused in a script as every defined agent was, against `builder` alone let through, or other defined types
  too (`docs/process/AGENT_MODEL_BY_WORK_KIND/history.md`, its 470 T116 entry).
- **Rejected**: `builder` refused: no script could send a builder the right way, since a marked one passed only on an ad-hoc type,
  which loads the root `CLAUDE.md` (470 T116's line). Other defined types let through: a script would skip their check guards.
- **Taken**: the `builder` exception in `defined_type_outside_refused` (commit `4ef30d6c92`'s Decisions); the reason stands under
  that rule in `why.md`.
- **Reopens**: another defined type that pins no model and is to be sent from a script.

## The saved close-out's own agents (2026-12-16, 485 T133, T156, T157)

- **Weighed**: the close-out run through `check-wave`, against a saved workflow allowed its own list of types
  (`docs/process/audits/close-out.md`).
- **Rejected**: `check-wave`: its units are known before the run, and a close-out's prompts are printed during it.
- **Taken**: the exception in `defined_type_outside_refused`, for that file alone, with `spec-fidelity` on its list (485 T156) and
  an exact copy let through (485 T157); the reasons stand under that rule in `why.md`.
- **Reopens**: a check the close-out dispatched that a guard of a hand launch would have refused.

## What the conversion found (2026-12-24, 519 T85)

- **Weighed**: the Workflow guard's rules left without an owner, against taken here, where this decision's old history recorded them
  and `docs/process/AGENT_MODEL_BY_WORK_KIND/why.md` points for them.
- **Taken**: taken here. The repeated-block rule, which the old text also held, stays with `docs/process/AGENT_SHARED_PROMPT_IN_FILE/`
  alone, and the model a script's call names with `docs/process/AGENT_MODEL_BY_WORK_KIND/`. The text stands where the code passes a `WAVE_OK` with no reason of its own (`wave_ok_with_reason`). No
  open task holds that fault; the entry below says why.
- **Reopens**: a wave seen to pass on a bare `WAVE_OK`.

## Where the code and the text disagreed at the close-out (519 T85, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `WAVE_ESCAPE` in `agent_prefix_hooks.rs` (first filed as part 1 of 522 T55): `wave_ok_with_reason`. `waved` in `agent_prefix_hooks.rs` (522 T55): `fourth_launch_refused`.
- **Taken**: the text of both rules stands. For `fourth_launch_refused` the code is to follow (522 T55). For `wave_ok_with_reason` the
  withdrawal of 502 T60 on the GM's word (2026-12-23) stands, and the code stays as it is: part 1 was taken out of 522 T55 on
  2026-12-24. That withdrawal's line names `AGENT_PREFIX_OK` alone, but its third part is this same fault, a pattern of the same shape
  in the same file crossing line ends, and its reason, never seen to happen, is not particular to one token. Its other reason, the
  cost of a hash store, belongs to 502 T60's identical-prompt part and has no bearing here.
- **Rejected**: the text brought to the code: it would accept the two faults `why.md` states under `fourth_launch_refused` and
  `wave_ok_with_reason`.
- **Reopens**: hand waves let through on a bare `WAVE_OK` prove as well justified on review as those whose prompt states a reason; hand launches sent within ten seconds of a check-wave run of their type are found to be that wave's overflow, waking the session as a hand wave does (522 T55).

## The escape's reason read on its own line (2026-12-26, S1985)

- **Weighed**: the pattern of `WAVE_OK` and `GP_OK` left as it is, as the withdrawal of 502 T60 had it, against the shared reader.
- **Taken**: the shared reader, for the reasons in `docs/process/GUARD_ESCAPE_STATES_REASON/history.md` under S1985. The other faults of
  502 T60 stay as they were left.
- **Rejected**: the pattern left: it passes a token whose reason cannot be recorded.
- **Reopens**: a prompt whose true reason stood on the line below its token, refused, once.
