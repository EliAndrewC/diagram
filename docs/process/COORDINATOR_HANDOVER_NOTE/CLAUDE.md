The coordinating session's state is written to a file only when asked for; no size of its context stops or restarts it

- `handover_by_hand`: `make coordinator-handover` writes `<git common dir>/l7r-handover/<utc>.md` only when the session or the GM runs it.
  No Stop is held, and no new session is handed the file, at any context size. Instead of a restart the session compacts by itself, and the
  file is read where the compaction's summary lost a state or the GM's words.
- `stop_noted`: each Stop of the coordinating session writes its id, transcript and context to `l7r-handover/session.json`, silently, for
  the command to read. Not noted: a subagent, a page session (`L7R_PAGE_SESSION`), a session standing in any tree but the coordinator's, a
  repository whose pool holds no builder's tree, and a context that cannot be read. `TRANSCRIPT=` and `SESSION=` name another.
- `states_from_targets`: each state in the file is its make target's own output, cut at `SECTION_LINES` (150, a GUESS) lines with the
  target to run for the rest.
- `gm_words_carried`: the GM's messages stand in their own words, the last `GM_MESSAGES` (30, a GUESS), each cut at `MESSAGE_CHARS`
  (2,000, a GUESS), the number left out said. Each handover carries the last one's forward, whichever session wrote it.

No escape: nothing is refused.
