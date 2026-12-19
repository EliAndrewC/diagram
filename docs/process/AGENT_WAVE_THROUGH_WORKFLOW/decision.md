# AGENT_WAVE_THROUGH_WORKFLOW: a wave of agents of one type runs through one workflow

## The decision

A wave of 4 or more agents of one type is launched through the `check-wave` workflow, which wakes the main session once, rather than by hand, where each finished agent wakes it again. The GM asked that the fan-out recommendations be carried out (feature 383 amendment 7). The record of his words: `specs/383-tooling-caches-and-hourly-step-back/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| **A BLOCK EVERY DISPATCH SHARES GOES IN THE AGENT FILE; A WAVE GOES THROUGH `check-wave`** (GM 2026-10-17: *"if I run a subagent and then I am ... giving it ... a unique sentence for its prompt, and then I put 10 kilobytes of context after that, then none of that gets cached"*). Only a subagent's system prompt - its agent file - is reused across launches: the first message, holding the instruction files and the launch prompt, has no cache breakpoint, so a block repeated across launch prompts is written fresh every time WHEREVER it sits (specs/383 research R16, a proxy capture; the guard first landed passing a block placed first, on a wholly identical prompt taken for a rule - corrected the same day). A wave of 4 or more of one type goes through a workflow (amendment 7, research R20: each hand-launched agent wakes the main session when it finishes - 5,544 wakes a month re-reading a median 405k tokens - and a workflow wakes it once; the stagger this replaced, "the first alone", cost a main-session turn of ~92k to save ~3.4k a launch). The 2026-10-10..17 census: spec-fidelity's instruction files ~22k tokens fresh per dispatch (~12% of subagent spend), the ad-hoc triage agents ~29k, the modal checks' bundles 15-17k characters of guidelines each (R13) | `rust/guard/session/src/guards/agent_prefix_hooks.rs pretool` (PreToolUse, `Agent`), its decider `rust/guard/session/src/guards/agent_prefix_hooks.rs`: a prompt is compared with the session's earlier ones of its type and model (the last 30 that passed, in `<git dir>/l7r-agent-prompts/`), run by run of identical lines; a run of 2,000+ characters is refused wherever it sits, with the agent-file fix; a prompt identical as a whole passes; a 4th launch of a type within ten seconds is refused with the `check-wave` call (`WAVE_OK: <reason>` keeps a batch hand-launched; a `check-wave` unit, `L7R_WAVE_UNIT=1`, is not counted). `AGENT_PREFIX_OK: <reason>` in the prompt, recorded. `tests/hooks/test-agent-prefix-hooks.sh`; `specs/383-tooling-caches-and-hourly-step-back/` amendment 6 |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `WAVE_WAIT_S` (shared `checks/rounds.rs`) | 6 h | GUESS (451 T505) | the longest `check-wave` agent's run after its queue (`check-passes.jsonl`'s wall cells: 585 s of 362, 2026-11-27) |
