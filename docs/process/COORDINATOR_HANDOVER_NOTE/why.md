A compaction's summary rewrites what it keeps, so it can lose the exact words the GM used or a state of the lane. A file written beside it
keeps both.

- `handover_by_hand`: the GM chose that the session compacts by itself and is never started again, so no moment requires the file, and
  it is written when someone wants it.
- `stop_noted`: only a hook is told where the session's transcript is; a make command is not, and it needs the transcript for the GM's words.
  - It is written at every Stop, so the command finds it whenever it is run. It says nothing, since the Stop needs nothing from it, and a
    note that cannot be written is left to the next Stop.
  - The other sessions are left out because one note is kept: theirs would replace the coordinating session's, and its handover would be
    written from the wrong transcript. A repository whose pool holds no builder's tree has no builders to coordinate, so no session of it is the
    coordinating one. Why a context that cannot be read leaves no note, where the transcript is known, is unexplained.
- `states_from_targets`: one reading of each state, never a second that could differ. 150 lines stood above the longest section of the
  one file seen when it was set; it and the two bounds below limit the file's size: the one trial file, measured 2026-12-02,
  was about 9,000 tokens.
  - Owed items, the builders with their briefs and the lane's batches and repairs are what a fresh session was first thought to need. Why the
    items waiting on the GM, the pool, the queues and the knobs stand beside them, and no other state, is not recorded.
- `gm_words_carried`: a reader needs the GM's directions as given, and a direction outlives the session it was given to.
  - What was said between a session's handover and its end is in no handover, so the next one reads it from the transcript that
    the log names. A log line that names none adds nothing.
