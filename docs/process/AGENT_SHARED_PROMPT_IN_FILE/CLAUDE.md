What agents' launches share stands first, in the agent file or system prompt; a prompt repeating a block is refused

- `unchanging_first`: every launch, an `Agent` call's, a workflow's or any headless `claude -p` one, puts what is the same each time in the
  system prompt, and what is particular to it (its tree, its task, the date) last.
- `shared_text_in_agent_file`: what every dispatch of a type needs stands in its agent file, `.claude/agents/<name>.md`; a job
  that recurs with no file gets a new defined agent. The launch prompt carries only what is particular to its unit.
- `repeated_block_refused`: an `Agent` prompt holding a run of identical lines of `SHARED` characters or more (2,000, a GUESS)
  from an earlier dispatch is refused wherever the run sits. Instead: move the run into the agent file, and dispatch
  again.
- `prompts_compared`: a prompt is compared with the same session's earlier prompts of its agent type and model alone, among the
  session's last `KEEP` (30, a GUESS) that passed, each by its first `CAP` characters (65,536, a GUESS).
- `identical_prompt_passes`: a prompt identical as a whole to an earlier one passes.
- `escape_with_reason`: `AGENT_PREFIX_OK: <reason>` in the prompt, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, passes a
  repeated block where that shape is right for the dispatch, and is recorded. It opens `repeated_block_refused` alone.
