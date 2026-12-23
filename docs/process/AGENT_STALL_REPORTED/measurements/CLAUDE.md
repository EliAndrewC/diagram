- The reports: `make guard-log GUARD=agent-stall SINCE=<date>`, which reaches back about 30 days. A watch under a `Monitor` writes
  no row, so its reports are not counted.
- Right or wrong: each reported agent's transcript, `~/.claude/projects/*/<session>/subagents/agent-<id>.jsonl`. A record written
  after the report means the agent was not stalled. Old transcripts are swept, so only recent reports can be judged.
