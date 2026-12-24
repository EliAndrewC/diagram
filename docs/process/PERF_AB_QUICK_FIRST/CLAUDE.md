A wide timing comparison of two engines waits for a quick one of the same pair

RETIRED 2026-11-07, nothing in its place: the command that held these rules was deleted with the Python engine, so nothing fires today.
The rules as decided:

- `quick_first`: a comparison at more than one seed or more than one size, or the full sweep (`FULL=1`), is refused before it rolls
  unless a quick one, one seed at one size, of the same two engines is on record. The refusal prints the quick command: run that,
  iterate on it, then ask for the wider run. Escape, for a case that truly needs the wider run first: `PERF_AB_QUICK_OK="<reason>"` on
  the command, logged as guard `perf-ab-quick-first`.
- `same_two_engines`: the pair is matched by the two engines' code, docstrings aside, never by commit; the record is kept
  in the repository's git directory (`perf-ab/quick/`) and is never committed.
- `never_on_a_time`: what is refused is the skipped step; no timing, however slow, refuses anything.
