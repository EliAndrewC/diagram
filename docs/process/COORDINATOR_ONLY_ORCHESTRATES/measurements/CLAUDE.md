- `git-writes.py` - a one-off reader of a main-session transcript: each Bash call since a time and each git write verb in it, with
  its tree and escape, as TSV. Run in `results/2026-11-29T17-29-52Z/` as `python3 ../../git-writes.py <transcript.jsonl>
  <since, ISO UTC> > git-writes.tsv`; run again the same way on the current transcript.
- `make guard-log GUARD=coordinator SINCE=<date> [EVENT=<event>]` - the guard's firings read from the event logs, by event and
  case; each run's `commands.txt` holds the calls as run.
