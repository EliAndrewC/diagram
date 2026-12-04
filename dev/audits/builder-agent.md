---
kind: adopted
title: builders and read-only measurements launch on defined agents that omit CLAUDE.md
for: a builder is dispatched as the `builder` agent and a read-only measurement as `measure-reader`, each carrying omitClaudeMd: true, so neither loads the root and user CLAUDE.md files a general-purpose launch does; make builder-brief's note names the type, the lane's headless builder runs `claude -p --agent builder`, and the guards that tell a builder from a check (l7r_shared::builder_brief::defined_check) keep `builder` a builder
measured: 2026-12-04
measurement: bytes, not a live launch - the root CLAUDE.md 22,221 and the user's 5,638, 27,859 bytes (~7k tokens, GUESS at 4 bytes a token) loaded on every general-purpose launch; what a builder needs of them moved into scripts/container/builder/common.md (+~2.4 KB, read by every brief already) and builder.md's body (~1.4 KB), so ~24 KB less a builder launch (470 T103)
first-audit: a builder's first assistant row's input (input + cache read + cache write tokens) in its transcript, over the first day of builder dispatches after this lands, against a like day of general-purpose builders before it
command: make task-time SINCE=24h; the first `usage` row of each builder transcript under the session's subagents directory
falsifier: builders launched as `builder` start no lower than general-purpose ones did, or miss a rule the CLAUDE.md files gave them (a house-style, git or research-label slip a review finds that common.md does not state)
threshold: a first-call context at least 5k tokens under the general-purpose baseline (GUESS), and no review finding traced to a rule missing from common.md
cost: none at run time; the rules a builder needs now live in two places (CLAUDE.md for the session, common.md for builders) and can drift
last-audited: never
cadence-days: 30
covers: .claude/agents/builder.md
covers: .claude/agents/measure-reader.md
---

470 T103, the GM 2026-12-04: "I thought we were setting it for this specific reason, so we could tightly control how much got
loaded into each subagent". All 32 defined agents carried omitClaudeMd: true, but builders and ad-hoc measurement agents
launched as general-purpose, so the setting never reached them. The builder agent pins no model or effort (agent_models.rs's
SESSION_TIER): builders ran on the session's model before, following the GM's switch. measure-reader is pinned sonnet/medium,
CLAUDE.md's tier for reading and extracting. Not yet enforced: a builder dispatched as general-purpose is not refused (470 T107).
