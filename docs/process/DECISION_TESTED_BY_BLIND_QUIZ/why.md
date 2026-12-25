A decision's files are written by someone who already knows the decision, and so is any review of them against their sources. Neither shows
what a session that has only the files takes from them. A reader who answers confidently and wrongly shows it.

- `key_from_sources`: what the files leave out must still be in the key, or the quiz could not show that it is missing.
  - `refs.json` may be named because it is generated: it lists the files citing the decision, where a scenario's key is found.
  - A history question's source is checked for `history.md` alone; that it names no other file of the decision rests on the writer's orders
    and on `writer_saw_no_file`.
  - Transcripts cost the most to read, so they come last, and only the pilot reads them freely.
  - The writer's reading list is also meant to follow the files citing the decision to the tasks behind them. The code falls short: it
    looks for the citation with the name in backticks, and most citations now have none, so most citing files are passed over.
- `half_scenarios`: history questions alone do not show whether the rules themselves can be applied. The 10, the half and the 2 in 5
  (`QUESTIONS`, `SHARE`) are GUESSES; the 2 in 5 is the half with some slack.
- `writer_saw_no_file`: the harness attaches a directory's `CLAUDE.md` to a read of any file in it, so a writer can see the card
  without asking for it. The writer is therefore given a copy of `refs.json`, and its transcript is looked at.
  - The check sees names, not reads: a file of the decision reached by a path that does not name the directory is not seen.
- `readers_see_files_alone`: the quiz's own directory holds the key, so it is left out of the reader's copy.
  - The limit: Read opens any path, and no check looks at what a reader opened, as one does for the writer. Only the reader's orders
    keep it to its copy. No source says what to do with a run whose reader read elsewhere.
  - The control without `history.md` shows what the history adds: over all runs it could not tell in 46 of 114 answers, the reader in 38 of
    297 (`measurements/results/2026-12-25T05-25-00Z/counts.tsv`). It is kept to first runs for its cost.
  - The full-source control read 2.3 million tokens in its one run, against the reader's 0.3 million, so it is the pilot's alone
    (`docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/quiz/2026-12-12T05-37-51Z/tokens.tsv`).
- `graded_on_key_alone`: "cannot tell" is a gap a session notices, and it goes and looks. A confident wrong answer is acted on, so it
  alone fails a run. The tool prints the bar and holds nothing on it.
  - No source says why the grader may not consult the decision's files or sources. That line too rests on its orders: its bundle holds
    neither, and it could open them.
- `rerun_on_change`: the same files and questions would only repeat the answer. The decision's files here are the card, `why.md`, `history.md`
  and its parts, `ident.json`, `measurements/CLAUDE.md` and an old layout's `decision.md`; `refs.json` is generated, and a measurement's
  scripts and runs state no rule.
- `run_by_hand`: the quiz served to find out what a decision must capture. What it taught is now in the format's capture rules, which every
  conversion is reviewed against, and its cost was no longer worth paying each time.
