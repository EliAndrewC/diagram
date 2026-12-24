One agent given several maps reviews them one after another, though the reviews share no work. One settlement-review over four maps
took 11 of a feature's 36 minutes, its longest single wait, with "one map per agent" already in the reviewer's contract: nothing
enforced it, and the line `make verify` printed asked for one agent over all four. So the tooling makes the right dispatch the easy
one and the wrong one impossible.

- `one_unit_each` has no escape because no case wants several units in one agent. It covers the five review checks, which are one
  family, each owed on its occasion; the record checks and the reviews of a plan or a spec are not review checks and are not counted.
  It is asked before the agent starts, since a serialized review found afterward has already cost its time.
  - The unit is a check and its subject, not a map: one map may owe a `glyph-check` for each of two elements, two units and so two
    agents.
  - Where the code falls short: a dispatch with no `UNIT:` line is counted by its maps, so one asking in prose about two elements of
    one map passes as one unit. That is a fault of the code; the rule refuses it.
- `units_counted` reads the snapshot folders before the bare names, because a prompt for one map may mention another for comparison;
  bare names alone would refuse it, and folders alone would let a prompt citing none review several maps. A `UNIT:` line comes from
  the prompt files, so a session dispatching from them never meets the count by name. Maps nobody owes count too: a spot check of two
  serializes as an owed review does.
- `prompt_per_unit` hands over the prompt so that nobody has to remember the shape. It covers the owed units alone; a spot check has no
  prompt file, and the refusal says so beside its name. Which units are owed is `REVIEW_OWED_ON_OCCASION`'s.
- `sent_together` is asked, not enforced: a hook can refuse a call, but cannot launch an agent, split one call into several or make a
  session put several calls in one message.
  - Where the code falls short: the refusal says "all in this same message", but the line `make verify` prints when the gate is green
    says one agent a unit and leaves out that they go together. That is a fault of the code.
- `span_recorded` can judge only once the last owed unit is out, when the agents already run, so it refuses nothing. The 60 s
  (`PARALLEL_SPAN_S`) is a definition, not a measurement: calls of one message land within seconds, and a later one is at least a
  model turn after. It reads the units owed at that moment, each at the same engine key; a dispatch of a unit not owed is no part of
  the span.
