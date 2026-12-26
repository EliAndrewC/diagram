- `tally.py` in the latest run's directory, over `make guard-log ... FULL=1` listings of the four guards for a two-week window: the
  refusals of `decided_first`, `page_frozen`, `round_edits_alone` and `plan_text_held`, and the escapes with their reasons.
- Its limits: an escape's reason is sorted by its words, so one that says the edit was the round's own is taken at its word;
  `round_not_resent` shares its log rule with the round arbiter's holds and is told apart by its message alone; `held_text_restored` and
  `dead_hold_dropped` write no line the tally reads.
- `2026-11-27/t387-hold-writes/` and `2026-11-27/t489-dead-hold/`: what a plan hold cost each Bash call, before and after two changes.
- `2026-12-22/502-t44-checks-state-lock/`: how long a call's end waited on the check state's lock, before and after the state was split.
- `results/2026-12-25T23-05-00Z/`: `bench.py`, a check's dispatch, launch and return and six launches at once on a copy of the live check
  state, two builds of the guard by turns.
- `results/2026-12-26T01-02-00Z/`: `late.py`, how long after its dispatch a check's agent returned; and `bench.py` above run again.
- `results/2026-12-26T21-50-00Z/`: `lost.py`, over every check on record: the replies that ended before a sibling sent on their page, and those that edit a
  page their check was not sent on.
