An ad-hoc agent's model follows the kind of work it does, named by the caller

- `reading_names_sonnet`: a dispatch that reads, fetches, translates or extracts names `model: "sonnet"`; `haiku` passes too, for a
  plain page description alone.
- `judging_inherits_session`: one that judges or builds names no `model` and carries a prompt line of its own,
  `SESSION_MODEL: <what it judges or builds>`, the reason two words and eight characters or more. One that does both judges.
- `undecided_refused`: an ad-hoc dispatch (its type has no file under `.claude/agents/`) with neither is refused. One with both `sonnet` or
  `haiku` and the line passes and runs on the model it names, the line deciding nothing: drop the line if it only reads, the `model` if it
  judges or builds.
- `other_names_refused`: one naming any other model is refused, the session's own included.
- `line_on_measured_types`: the line passes only on `general-purpose`, `Plan` and `claude`; any other ad-hoc type names `sonnet` or
  `haiku`, or the work goes to `general-purpose`.
- `file_decides_defined_type`: a defined type whose file pins a model passes whatever the dispatch names; one whose file pins none, or
  `inherit`, runs on the session's model, owes no line, and is refused when a model is named.
- `fork_passes`: a `fork` passes, recorded.
- `scripts_held_alike`: a Workflow script's ad-hoc `agent()` call is held to these rules, the line anywhere in the call; a call with no
  `agentType` may only read, on `sonnet` or `haiku`. A script's `builder` call passes with no `model`, while its file pins none,
  and is refused with one.

No rule has an escape: send the dispatch again in the form its refusal prints.
