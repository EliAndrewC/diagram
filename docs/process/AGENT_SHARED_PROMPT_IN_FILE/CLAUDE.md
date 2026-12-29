What agents' launches share stands first, in the agent file or system prompt; a prompt repeating a block is refused

- `unchanging_first`: every launch, an `Agent` call's, a workflow's or any headless `claude -p` one, puts what is the same each time in the
  system prompt, and what is particular to it (its tree, its task, the date) last.
- `cache_kept_as_needed`: an agent that the lane's runner starts, a builder among them, keeps its prompt cache 5 minutes; a tier-cycle,
  which waits long between calls, an hour. The runner sets it at the launch; a page session and the coordinator keep theirs an hour too. A
  builder goes back to an hour where its gaps grow (`history.md`, "Builders at 5 minutes"). `builder-confine` cuts a runner-started
  builder's call that waits on a run to what its message has left of 240 s, so its next turn finds the cache; a run of the builder's
  own, which a cut would lose, it refuses where the call says it waits past that (`BUILDER_CONFINE_OK`). No other escape.
- `first_of_a_wave_alone`: of several launches of one agent and model that a program or a script starts at once, the first goes alone and the
  rest once it has begun to answer, by its transcript and not by a fixed wait; none waits where the opening is in the cache already. No
  escape. `model-trial` does it by itself, giving up after 60 seconds (`HELD`, a GUESS); a workflow staggers its own launches.
- `builder_listed_its_agents`: a builder that the runner starts is listed only the agents builders start (`STARTS`, in
  `rust/gate/crates/lane_dispatch/src/dispatch/builder.rs`), and Claude Code refuses it any other. No escape: a kind of agent that a
  builder's work comes to need is added there.
- `shared_text_in_agent_file`: what every dispatch of a type needs stands in its agent file, `.claude/agents/<name>.md`; a job
  that recurs with no file gets a new defined agent. The launch prompt carries only what is particular to its unit.
- `copy_written_at_promotion`: where an agent file repeats a page that has its source elsewhere (the modal guidelines), the promotion from
  `staging` to `develop` writes the stale copy again before it takes a snapshot, in a commit of its own that the snapshot's row names. It
  leaves the tip as it stands, for the check to judge, where its build does not hold the rule the copy is written by, the sync is
  refused, or the copy would pass the 20,000-byte bar. A builder owes nothing for it; by hand: `make agent-sync`.
- `repeated_block_refused`: an `Agent` prompt holding a run of identical lines of `SHARED` characters or more (2,000, a GUESS)
  from an earlier dispatch is refused wherever the run sits. Instead: move the run into the agent file, and dispatch
  again.
- `prompts_compared`: a prompt is compared with the same session's earlier prompts of its agent type and model alone, among the
  session's last `KEEP` (30, a GUESS) that passed, each by its first `CAP` characters (65,536, a GUESS).
- `identical_prompt_passes`: a prompt identical as a whole to an earlier one passes.
- `escape_with_reason`: `AGENT_PREFIX_OK: <reason>` in the prompt, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, passes a
  repeated block where that shape is right for the dispatch, and is recorded. It opens `repeated_block_refused` alone.
