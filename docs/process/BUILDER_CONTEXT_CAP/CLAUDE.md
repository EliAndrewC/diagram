A builder reads files in parts; past 300,000 tokens of context it may only write its handoff, after a band to 340,000.

- `builders_only`: only a builder is read - a subagent of type `builder` or naming no `.claude/agents/` file, or the lane
  runner's headless builder (`KARO_LANE_AGENT`, a `BUILDER-BRIEF` first prompt); the main session and a defined agent pass.
- `own_iteration`: a builder's context is its own transcript's last assistant usage, its own last iteration (an advisor call's
  left out); a last call past the read's `TAIL_BYTES` (16 MiB, a GUESS), or a transcript that will not read, passes.
- `cap`: past the setting `builder-context-cap` (300,000, measured) and the band, every call but the handoff exit is refused, naming the
  file and the next step: write it and stop. Escape: `CONTEXT_OK="<reason>"` in a Bash command, or `make context-ok AID=<agent id>
  WHY="<why>"` for an hour of any tool.
- `unedited_told`: a code builder past two thirds of the cap (200,000, measured) whose tree holds no change written since its session
  began is told once, by a notice, to build one part that compiles, file the rest and hand in; not a measurement, a fix-up or a lane
  repair. It refuses nothing, so no escape.
- `handoff_exit`: the exit is a Write, Edit or Read of `<git common dir>/karo-handoffs/<task>-<agent id>.md`, of the builder's
  report `karo-reports/<feature>-<task>.md`, or of a handoff its brief names there, which a conversion's source notes (`-sources.md`) are
  not; the git dir is the session's tree's. It holds what is left with the next command, what each changed file's change does, and what
  was read that the next step needs, by path and line; the next brief says not to read that again, nor the whole diff. The brief's file on the task's rule stands in another folder, `karo-task-rules/`.
- `wrap_up_band`: from the cap to 40,000 past it (`CEILING_TOKENS`, a GUESS) the stop point's steps, reads and a `cp` to `/tmp`, the
  handoff or the report pass, each recorded `wrap-up`; code and any other dispatch are refused naming what is left. Escape as `cap`.
- `stop_point_split`: a code builder (its brief has a line opening `STOP POINT`) is refused a `claims-triage` or `impl-drift`
  dispatch at any context. Escape: `SPLIT_OK="<reason>"` in the prompt.
- `no_sub_agent`: a code builder (`STOP POINT` brief) may not fork or start a sub-agent other than a defined check of its tree (the
  plan review, a `message-check`); it does the work itself. Escape: `SPLIT_OK`, as above.
- `resume_refused`: a `SendMessage` to a builder past the cap, or whose brief's task has landed or been ticked since its dispatch,
  is refused naming a fresh dispatch with the handoff. Escape: `CONTEXT_OK="<reason>"` in its `summary`.
- `idle_shared`: the idle check reads the same cap, naming a builder past it for a fresh dispatch, never a wake. No escape.
<!-- PROCESS: GUARD_FIRINGS_LOGGED.refusals_budgeted -->
- `call_reads_barred`: a pool builder's call whose file reads together print more than the knob `builder-read-bar` (16,000 bytes, set on what refusals
  were measured to cost; 0 is no bar; half as much again while its context is under a third of `cap`) is refused before it runs, naming each file's bytes and the ranged read to use; a file its brief orders read whole is not counted. Escape:
  `WHOLE_READ_OK="<reason>"` in a Bash command, or a brief line `WHOLE_READ_OK: <reason>`. Its refusals have a budget of their own, not the
  10 a day of `GUARD_FIRINGS_LOGGED.refusals_budgeted`: at most 1.2 turns with a read refused a builder (`make builder-turns`), a count
  a day growing with the builders at work.
- `conversion_reads_in_parts`: a builder converting a process decision reads its sources by search and writes each file once that
  part's sources are read (`docs/process/conversion-reading.md`). An instruction: nothing refuses, so no escape.
