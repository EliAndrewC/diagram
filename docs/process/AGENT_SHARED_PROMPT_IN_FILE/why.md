A subagent's request has one cache breakpoint a later launch can reach, at the end of its system prompt, which is its agent
file. The first message, holding the instruction files and the launch prompt, has none inside it. So a block that two launch
prompts share is written to the cache fresh each time, at 1.25 times the input rate, while the same block in the agent file is
read back at 0.1 times it. Both are the rates `make subagent-cache` prices by for the cache's 5-minute tier, stated without a
source in the research of 2026-10-17. Five minutes is the cache's lifetime for subagents: every cache write in the transcripts
measured then was of the 5-minute kind, and a proxy capture of the requests showed the same (2026-10-17).

- **`unchanging_first`: the cache matches from the first byte.** One early byte that differs makes everything after it a fresh write, so
  what varies goes last. First means inside the system prompt: a headless launch, too, shares no cache point after its end
  (measured 2026-12-04). The lane's launches and the page sessions' therefore drop the skills list and the claude.ai
  connectors, which none of them uses. They also keep the user's CLAUDE.md out of the messages: a tier review and a page session carry it
  in the system prompt, a builder not at all. A model trial's run does neither, since it replays a recorded launch.
  Measured 2026-12-04 on a first request, with the user's file in the system prompt for both, this took 53% off a builder's input cost and
  23% off a tier review's; for a page session, whose user's file alone was moved, 19% (2026-12-28). Nothing refuses a launch in another
  order, so the rule has no escape. The working directory and the git status are placed by Claude Code, after that point, and are left there.
- **`cache_kept_as_needed`: a write kept an hour costs 2, one kept 5 minutes 1.25, and a cache that ran out is written again whole.** So the
  longer life pays only where an agent waits. Of 253 past runs of the other agents 226 would have cost less at 5 minutes; builders would have
  lost a third of their price from 12-04 to 12-26, when they waited long on checks and reviews; since 12-28 they save by it. A tier-cycle waits on its reviewer, and none ran to be
  counted, so it is left as it was. A shell hands the variable on to what it starts, so each launch that keeps an hour takes it off.
- **`first_of_a_wave_alone`: an opening can be read back only once the first request that wrote it has begun to answer.** Launches made before
  that each write it whole. In the day to 2026-12-28 21:00Z 48 of 221 cold first calls were such, 398,000 tokens written again, 46 of
  the 48 trials: 13 by `model-trial`, 33 by one builder's own script. The GM named five seconds; the first answers took 1 to 21, so the answer is looked for.
  The lane's runner is not made to wait: none of its builders was cold for this. Nothing refuses a script that starts several at once;
  question 7 of the token list asks, and question 5 of the review list and the trial sheet say it to whoever writes a trial. Figures: `measurements/2026-12-28/s2676-cold-starts/results.md`.
- **`builder_listed_its_agents`: Claude Code writes every agent's description into each opening**, 20,563 characters, and a builder started
  nine kinds in 876 starts. Denying the rest takes them off the list. It names what is let through, so that a new agent is left out until a builder
  needs it; `general-purpose` is let through for a plan that names it, as one did. Figures: `measurements/2026-12-28/s2556-headless-launch/results.md`.
- **`shared_text_in_agent_file`: the one place that is reused.** Measured 2026-10-17: a defined agent dispatched again within
  the cache's five minutes wrote 2,317 to 3,132 tokens fresh, its prompt and the environment block, against 29,191 for an
  ad-hoc general-purpose agent, which carries the instruction files too (both from one table of back-to-back
  dispatches, the second over 42 pairs). Where several agents share one source, `make agent-sync` writes it into their files,
  so the copies cannot part from it. A job that recurs gets a file because an ad-hoc agent writes the instruction files fresh
  at every dispatch. How many dispatches make a job recur is unexplained: no source draws the line. The one sweep made
  (2026-10-17) judged each family of launches by hand: the claims triage (71 launches in the last week), the
  modal triage (38) and the research pass (7, each with the same standing rules) were given agents, while probes and audits of
  1 to 3 launches each, and the waves of closed features, were left as one-off. The rule stops at what is the same for every
  unit; two units that need the same page name it, and each reads it. No check refuses a bundle for repeated text now, only a
  launch prompt; why the refusal stops there is unexplained. `make subagent-cache` reports what a type's bundles repeat.
- **`repeated_block_refused`: judged at any position, each run by itself.** A shared block is no cheaper at the start of the
  prompt, so position decides nothing. Every run is judged, since a prompt can repeat a second, shorter block beside its
  longest. `SHARED` is 2,000 characters, about 500 tokens: a GUESS at where a repeat starts to count beside the roughly 2,500
  tokens a dispatch writes regardless (measured 2026-10-17). A run is of whole identical lines, so a block whose every line
  differs by a word is not seen; no source explains that boundary. The rule judges a prompt's text, never the number of
  launches: how many agents of a type may be launched by hand, which the same guard file decides, is
  `docs/process/AGENT_WAVE_THROUGH_WORKFLOW/`'s. The guard runs on the `Agent` tool alone, and no `Agent` hook fires for an
  agent a workflow launches. So `workflow_hooks.rs` puts each unit of a `check-wave` run, and each verify
  step it declares, through the `Agent` hooks before the run starts, and a repeated block there refuses the whole run. The
  prompts of any other workflow's `agent()` calls are not compared; why the rule stops there is unexplained.
  The code falls short of the rule in one way, a fault: in a headless session the fourth launch of a type within ten seconds
  passes without its blocks being compared.
- **`prompts_compared`: type and model, because the fix is that type's file.** Another type has another system prompt, so the two
  could share nothing whatever their prompts held. The guard keeps the prompts it passed under the git directory, in
  `karo-agent-prompts/`, a file a session. `KEEP`, 30 prompts, and `CAP`, 65,536 characters of each, are GUESSES no measurement
  sized: a repeat of an older prompt, or past the cut, is not seen. Why the comparison also stops at the session and at the
  model is unexplained. A store that cannot be read passes the prompt. The headless fourth launch that
  `repeated_block_refused` names is not kept for later comparison, a fault.
- **`identical_prompt_passes`: the one repeat the cache does reuse.** A first message identical to the last byte is read back
  whole, so refusing it would save nothing. The cache keeps it five minutes, and the guard passes it at any age; no source weighs
  that difference. The code falls short of the rule in two ways, both faults: it refuses an identical prompt where another kept
  prompt of its type and model shares the block, and it takes two prompts for identical when their first `CAP` characters are.
- **`escape_with_reason`: for a repeat the file cannot take.** The cases met are a seeded measurement run, whose prompts must
  match, and a builder's printed brief sent again for a fix round. The reason is asked so the guard log shows which dispatches
  repeat a block by choice; a bare token is refused as if it were absent, and so is a one-word reason. The floor
  is `GUARD_ESCAPE_STATES_REASON`'s for every guard's escape; a reason is
  read to the end of the token's line and no further.
