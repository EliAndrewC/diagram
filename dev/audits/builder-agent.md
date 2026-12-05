---
kind: adopted
title: builders and read-only measurements launch on defined agents that omit the root CLAUDE.md
for: a builder is dispatched as the `builder` agent and a read-only measurement as `measure-reader`, each carrying omitClaudeMd: true, so neither loads the root CLAUDE.md a general-purpose launch does; make builder-brief's note names the type, the lane's headless builder runs `claude -p --agent builder`, and the guards that tell a builder from a check (l7r_shared::builder_brief::defined_check) keep `builder` a builder
measured: 2026-12-04
measurement: live launches, first `usage` row (input + cache read + cache write tokens). BEFORE: general-purpose builder dispatches (a BUILDER-BRIEF prompt) 2026-12-02 05:00Z to 2026-12-04 12:33Z, root CLAUDE.md 22,221 bytes - n=358, median 40,804 (p10 40,482, p90 41,741); headless `claude -p` builders, no --agent, same window - n=28, median 32,973 (32,078-34,320). AFTER, paired probes on 2026-12-04 at the batch tip (root 8,284 bytes after 470 T101), same prompt and parent: Agent dispatch general-purpose 21,128, `builder` 18,935 (-2,193); headless `claude -p` 32,134, `claude -p --agent builder` 30,537 (-1,597); the headless builder of repair r214 (`--agent builder`) 33,116 with a 6,161-byte brief. The headless `--agent builder` launch still carried the user's ~/.claude/CLAUDE.md (5,638 bytes, seen in its own context): omitClaudeMd drops the root file, not the user's. THE USER'S FILE BY LAUNCH KIND (470 T112, probed 2026-12-04, Claude Code 2.1.333, one-turn probes asking the agent whether its context held the user file's heading "Voice-to-text mis-transcriptions" and the root's "container-mounts"): an Agent-dispatched `builder` does NOT load it (T112's own builder, so dispatched, found neither in its context; omitClaudeMd's schema text: "without the user, project and local CLAUDE.md instruction files when it runs as a subagent"); a headless `claude -p --agent builder` DOES (USER yes, ROOT no, 30,551 tokens on the first call); the harness setting that drops it is `claudeMdExcludes` ("Glob patterns or absolute paths of CLAUDE.md files to exclude ... Only applies to User, Project, and Local memory types"), given on the launch as `--settings '{"claudeMdExcludes":["/home/agent/.claude/CLAUDE.md"]}'`: USER no, ROOT no, 28,301 (-2,250); `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` gives the same 28,301 but turns off every CLAUDE.md, the folder indexes a builder reads too, and `--setting-sources project,local` would drop the user's settings.json (its model, env and hooks) with it, so neither is the one to take. The lane's headless launch (rust/gate/crates/lane/src/dispatch/builder) does not pass it yet (filed as 470 T115)
first-audit: a builder's first assistant row's input (input + cache read + cache write tokens) in its transcript, over the first day of builder dispatches after this lands, against the BEFORE median above
command: make task-time SINCE=24h; the first `usage` row of each builder transcript under the session's subagents directory (a prompt containing BUILDER-BRIEF), and of each headless builder's under ~/.claude/projects/<tree>/
falsifier: builders launched as `builder` start no lower than a general-purpose dispatch of the same prompt, or miss a rule the CLAUDE.md files gave them (a house-style, git or research-label slip a review finds that common.md does not state)
threshold: a paired probe (same parent, same prompt) at least 1.5k tokens under general-purpose (measured 2,193), and the first day's builder median at least 4k tokens under the BEFORE median 40,804 (the root's 22,221 bytes were ~5.9k tokens at the probe's 3.8 bytes a token; T101 alone takes ~3.7k of that from every launch, GUESS); no review finding traced to a rule missing from common.md
cost: none at run time; the rules a builder needs now live in two places (CLAUDE.md for the session, common.md for builders) and can drift
last-audited: never
cadence-days: 30
covers: .claude/agents/builder.md
covers: .claude/agents/measure-reader.md
---

470 T103, the GM 2026-12-04: "I thought we were setting it for this specific reason, so we could tightly control how much got
loaded into each subagent". All 32 defined agents carried omitClaudeMd: true, but builders and ad-hoc measurement agents
launched as general-purpose, so the setting never reached them. The builder agent pins no model or effort (agent_models.rs's
SESSION_TIER): builders ran on the session's model before, following the GM's switch; probed 2026-12-04 on an Opus 5.5 session, a
model-less `builder` dispatch and a headless `--agent builder` run both ran claude-opus-5-5, and agent-model-hooks refuses a model
named on it (repair r214, review f214). The switch itself was probed the same day on a Sonnet session (`claude -p --model sonnet`,
the user's default opus): a model-less `builder` dispatch and `claude -p --model sonnet --agent builder` both ran claude-sonnet-5-5
(470 T111). measure-reader is pinned sonnet/medium, CLAUDE.md's tier for reading and extracting. Not
yet enforced: a builder dispatched as general-purpose is not refused (470 T107).
