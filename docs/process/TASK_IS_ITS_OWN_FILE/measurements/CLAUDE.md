- The task files standing, how many are standalone or malformed, and how many tasks came as a file and as a line since the default changed,
  by the commands in a run's commands.txt.
- The bounds: a line counts as new where its feature and number stood in no list at the default's landing, so a task filed earlier on a
  branch that arrived later counts as new, and so does the line of a late note. The count does not say whether a tool or a hand wrote it.
- The tasks built in a compiling builder's tree whose commits changed documents alone, by `results/2026-12-25T18-30-00Z/docs-only.py`.
  Its bounds: a commit is joined to its task by the id its subject opens with, and a commit that only files a note counts for its task.
- The task files whose title or benefit speaks of time, processor or memory and whose types lack Speed-up, by
  `results/2026-12-25T20-05-00Z/speed-words.py`. Its bounds: it reads the finished and the open task files as they stand, with the words the
  filing reads, and does not say which of them are speed-ups.
- Of the tasks asked whether they are a speed-up, how many were then filed as one, by `results/2026-12-25T20-05-00Z/asked-answers.py` over
  `make guard-log GUARD=task-add SINCE=<day> FULL=1`. Its bounds: a task whose title was changed between the two filings counts as not filed.
- How rightly new tasks are typed, by `make filing-labels`: one line a look in `measurements.jsonl`, its rows in a folder of `results/`. Its
  bounds: the reader rules on its own reading, and a type both sides miss is not seen.
