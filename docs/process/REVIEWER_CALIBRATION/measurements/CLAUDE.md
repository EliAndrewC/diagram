- `results/<UTC>/`: a run - `commands.txt`, what was run and at which commit; `calibration.json`, the line `measurements.jsonl`
  records (`make reviewer-calibration JSON=1`); `calibration.txt`, the table and what the records cannot give.
- `2026-12-07/479-t39-reviewer-calibration/`: the run on the landings trigger, `measurements.jsonl` line 2, with its record of
  what moved since line 1.
- The sources: the review ledger's measured table (`.tooling/logs/review-ledger/`), every `specs/*/arbiter.jsonl` with the rows under `## Rulings` in the tasks' files and in `rulings/*.jsonl` (S1535) and the
  `[regresses: <ref>]` marks at the head of every task's line, open or closed, read by `l7r-gate reviews calibration`.
