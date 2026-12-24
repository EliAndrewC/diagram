- The refusals: `make guard-log GUARD=engine-freeze SINCE=<date>`, which reaches back about 30 days. For each, the reviews and rolls
  it lists: did one of them read, or run in, the tree of the edit? Read each review's `Review tree:` line in the first record of its
  transcript, `~/.claude/projects/*/<session>/subagents/agent-<id>.jsonl`. A refusal none of them justifies is wrong.
- The comment-only edits: of the refusals under a review that reads the edit's tree, those whose edit changes comments alone, counted
  over the span of the last 50 landed tasks, each taken as a task of its own.
- The misses: the verdicts of `<git common dir>/review-verdicts/` whose `verdict` field is NOT-REVIEWABLE and that were written since the last run. One
  whose reason is an engine that moved in the tree it read is a miss.
- With no map review dispatched in the span, no refusal is expected, so an empty log shows nothing either way: count the
  `agent-*.meta.json` of the five kinds written since the last run and say the figure beside it.
