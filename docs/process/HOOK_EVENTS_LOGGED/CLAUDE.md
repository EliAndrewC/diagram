Every hook event is a line of the feature's event log, so where a feature's time went is read and not remembered.

- `event_a_line`: each `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit` and
  `Stop`, whatever the tool, adds one line to `<git common dir>/l7r-events/<feature>.jsonl`.
- `never_refuses`: the logging never refuses a call and never prints, so it has no escape.
- `line_fields`: a line carries its time, session and event, and what applies of the call's category, make target, task, Edit digests,
  agent id, returned verdict and cost.
- `session_tree_log`: the log is that of the session's own tree, found by its claim and never by its name; else of the tree the call's
  working directory stands in.
- `own_task_filed`: a line goes to the feature and task its own words name. `feature.json` is asked last, and the line is then marked
  `fallback`. A task start over 72 h old (`STALE_START_S`, a GUESS) names no feature.
- `correction_followed`: a builder told `T<new>, not T<old>`, or whose own `make closing-checks`, `make decide` or `make task-start`
  names another task, files its later lines under the new one.
- `writes_named`: the end of a Bash call names, in `writes`, the files its command wrote.
- `program_writes_named`: for a Python program run from a heredoc or `-c`, those are the files its string literals write, each a file
  on disk.
- `report_reads_log`: `make feature-report F=<feature>` reads every tree's lines, and a session's transcript (`TRANSCRIPT=<file>`)
  where the log has none.
