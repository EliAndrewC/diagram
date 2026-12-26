- `results/<UTC>/`: a run - `commands.txt`, what was run, and `counts.tsv`, the triggers ruled by kind and ruling in the window of
  the last 50 landed tasks of main, the triggers owed when it ran, and the `ARBITER_OK` escapes in the guard log and the bypass
  log.
- The sources: every `specs/*/arbiter.jsonl`, the `## Rulings` of the tasks' files and `rulings/*.jsonl` (S1535; each ruling's `kind`, `ruling` and `utc`), the common git directory's
  `arbiter-owed.json`, `make guard-log EVENT=escaped`, and `git log main` for the window.
