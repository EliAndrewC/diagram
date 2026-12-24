One agent given several maps reviews them one after another, though the reviews share no work. One settlement-review over four maps
took 11 of a feature's 36 minutes, its longest single wait, with "one map per agent" already in the reviewer's contract: nothing
enforced it, and the line `make verify` printed asked for one agent over all four. So the tooling makes the right dispatch the easy
one and the wrong one impossible.

- `one_unit_each` covers the five review checks, which are one family, each owed on its occasion; the record checks and the reviews of
  a plan or a spec are not review checks and are not counted.
  It is asked before the agent starts, since a serialized review found afterward has already cost its time.
  - The unit is a check and its subject: `glyph-check` on two elements of one map is two units, so two agents.
  - Where the code falls short: a dispatch with no `UNIT:` line is counted by its maps, so one asking in prose about two elements of
    one map passes as one unit. That is a fault of the code; the rule refuses it.
  - It reaches the agents of a `check-wave` run, and so does `span_recorded`: before the run starts, the Workflow guard puts each unit
    and each declared verify step through the hooks an Agent call meets, this guard among them. One naming two review units refuses
    the whole run. Each that passes is recorded as dispatched then, not when its agent starts. The reason is
    `AGENT_WAVE_THROUGH_WORKFLOW`'s `units_guarded`: no `Agent` hook fires for an agent a workflow launches.
    It stops there: any other script that dispatches one of the five review checks by its type, inline or saved, is refused by the
    Workflow guard before it runs, with the `check-wave` call named (`AGENT_WAVE_THROUGH_WORKFLOW`'s `defined_type_outside_refused`),
    so none of the five starts from a script uncounted.
- `units_counted` reads the snapshot folders before the bare names, because a prompt for one map may mention another for comparison.
  A `UNIT:` line comes from the prompt files, so a session dispatching from them never meets the count by name. Maps nobody
  owes count too: a spot check of two serializes as an owed review does.
- `prompt_per_unit` hands over the prompt so that nobody has to remember the shape. It covers the owed units alone; a spot check has no
  prompt file, and the refusal says so beside its name. No source gives a reason for that boundary. Which units are owed
  is `REVIEW_OWED_ON_OCCASION`'s.
- `sent_together` is asked, not enforced. The 4 is `AGENT_WAVE_THROUGH_WORKFLOW`'s, not a measurement: it is where the
  recommendation the GM adopted put it. Four or more go as a workflow because it wakes the main session once, where each agent
  launched by hand can wake it when it finishes (`AGENT_WAVE_THROUGH_WORKFLOW`'s `wave_through_check_wave`).
  - `size-audit` and `fix-check` are not among `check-wave`'s jobs (`AGENT_WAVE_THROUGH_WORKFLOW`'s `wave_jobs_authorized`: the list
    is the GM's authorization, for named jobs only). Why these two were left off the list is unexplained. Their token is needed
    because the wave guard refuses the fourth launch of a type (its `fourth_launch_refused`).
  - Where the code falls short: the refusal says "all in this same message", but the line `make verify` prints when the gate is green
    says one agent a unit and leaves out that they go together. That is a fault of the code.
- `span_recorded`: the 60 s (`PARALLEL_SPAN_S`) is a definition, not a measurement: calls of one message land within seconds, and a
  later one is at least a model turn after. It reads the units owed at that moment, each at the same engine key; a
  dispatch of a unit not owed is no part of the span. No source gives a reason for either boundary.
