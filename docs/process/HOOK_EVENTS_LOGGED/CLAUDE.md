Every hook event is a line of the feature's event log, so where a feature's time went is read and not remembered.

- `event_a_line`: each `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit` and
  `Stop`, whatever the tool, adds one line to `<git common dir>/l7r-events/<feature>.jsonl`.
- `never_refuses`: the logging never refuses a call and never prints, so it has no escape.
- `line_fields`: a line carries its time, session and event, and what applies of the call's category, make target, task, Edit digests,
  agent id, returned verdict and cost.
- `session_tree_log`: the log is that of the session's own tree, found by the builder pool's registry or its claim and never by its
  name; else of the tree the call's working directory stands in.
- `own_task_filed`: a line goes to the feature and task its own words name. `feature.json` is asked last, and the line is then marked
  `fallback`. A task start over 72 h old (`STALE_START_S`, a GUESS) names no feature.
- `correction_followed`: a builder whom the main session's `SendMessage` tells `T<new>, not T<old>`, or whose own `make closing-checks`,
  `make decide` or `make task-start` names another task, files its later lines under the new one.
- `writes_named`: the end of a Bash call names, in `writes`, the files its command wrote.
- `program_writes_named`: for a Python program run from a heredoc or `-c`, those are the files its string literals write, each a file
  on disk.
- `computed_write_counted`: the guards that refuse a program's write (make-only, gate-write, readme) use the same reader. Beside a write
  to a path the program computes, make-only also counts a literal that is only tested, and gate-write one that names a directory;
  readme counts neither. A writer the reader does not read (`shutil.copy`, `os.replace`) counts as such a write.
- `other_lines_kept`: the log also holds two kinds of line that no hook event made, `BgEnd` (a background run's end) and `Phase` (a gate
  tool's step, the soft cap's stop or raise). The reports keep both apart from the events.
- `report_reads_log`: `make feature-report F=<feature>` reads every tree's lines, and a session's transcript (`TRANSCRIPT=<file>`)
  where the log has none.
