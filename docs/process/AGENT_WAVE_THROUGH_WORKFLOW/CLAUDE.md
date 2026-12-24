A wave of four or more agents of one type runs as one check-wave workflow, which wakes the main session once

- `wave_through_check_wave`: four or more agents of one type go as one call, `Workflow({name: "check-wave", args: {agentType:
  "<job>", units: [{label, prompt}, ...]}})`. Two or three stay plain `Agent` calls in one message.
- `fourth_launch_refused`: an `Agent` launch is refused when three of its type (`WAVE_N`), on any model, passed in the 10 seconds
  before it (`WAVE_S`, a GUESS). Instead: the call above; for a type that is no wave job, three now and the rest in the next message.
- `wave_ok_with_reason`: `WAVE_OK: <reason>` in the prompt, the reason two words or more, passes a batch that must be launched by
  hand together. It opens `fourth_launch_refused` alone.
- `headless_wave_passes`: a headless session's fourth launch passes, and is recorded.
- `wave_jobs_authorized`: `check-wave` runs the types of the WAVE JOBS list in `scripts/container/append-system-prompt.md`, for
  its units and their verify steps; any other is refused, with no escape. Only the GM adds one.
- `units_guarded`: each unit of a run, and each verify step it declares, meets every `Agent` guard before the run starts; one
  refusal refuses the whole run. Instead: fix or drop that unit and run again.
- `defined_type_outside_refused`: a script of its own that dispatches a defined agent is refused, with no escape, unless it is
  the saved `close-out` workflow with its own list of types. Instead: `check-wave`.
- `untyped_call_refused`: an `agent()` call with no `agentType` is refused. Instead: name one. `GP_OK: <reason>` in the script, two
  words or more, passes a deliberate untyped stage that only reads, and is recorded.
- `wave_dispatch_waits`: a unit's dispatch counts as running for 30 minutes before its agent is seen (`WAVE_PENDING_S`, a GUESS),
  and can be paired with its agent for 6 hours (`WAVE_WAIT_S`, a GUESS).
