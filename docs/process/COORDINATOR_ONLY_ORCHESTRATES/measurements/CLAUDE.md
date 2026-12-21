- `git-writes.py` - a one-off reader of a main-session transcript: each Bash call since a time and each git write verb in it, with
  its tree and escape, as TSV. Run in `results/2026-11-29T17-29-52Z/` as `python3 ../../git-writes.py <transcript.jsonl>
  <since, ISO UTC> > git-writes.tsv`; run again the same way on the current transcript.
- `make guard-log GUARD=coordinator SINCE=<date> [EVENT=<event>]` - the guard's firings read from the event logs, by event and
  case.
- `results/2026-12-21T10-37-27Z/commands.txt` - two one-off readers (483 T10) held in the file: `esc.py`, each escape token and
  its reason in a main session's transcripts as TSV, and `cls.py`, those rows sorted by cause; for when the guard log no longer
  holds the window.
