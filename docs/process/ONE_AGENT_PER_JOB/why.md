Two agents on one job cost it twice, and the second spoils the first's work: a second review's reply is written over the first's, and two
drafters write one `specs/` directory. The session that dispatches the second does not know of the first: the lane's runner started it,
or a notice made it look finished.

- `one_tier_cycle_a_batch`: a second review costs as much as the first, and its reply replaces the first's.
  - A recorded reply refuses as a running agent does, since a review after it is the same cost and the same overwriting.
  - The runner's agent that ended with no reply passes, because the runner then writes the owed line again for the session, whose
    dispatch is the one asked for. An agent lives where its process does and carries the batch's mark, so a process number used
    again by another program is not taken for it.
  - A subagent's dispatch is held too: whoever makes it doubles the work.
  - What it does not see: two dispatches of the session's own on a line the runner did not take, until the first's reply is
    recorded. Why the line is drawn there is not recorded.
- `one_drafter_a_feature`: the harness's own mark says whether an agent runs: it is written when the agent stops and taken off when a
  message resumes it.
  - `WINDOW_S` is there because an agent killed with its session is never marked finished. It stands past the 45 minutes that
    `.claude/agents/spec-cycle.md` lets a child go unchanged, so a cycle waiting on its review still counts as running.
  - `FIRST_LINE_MAX` bounds the read of a malformed transcript that has no line's end. A prompt past it would leave its feature unread, and
    a second drafter let through.
  - A resume is held as a dispatch is, since it sets a drafter to work; the resumed agent itself is not counted.
  - A cycle's own `spec-amend` passes: it is the one drafter, at work for its cycle. The guard
    passes every subagent's dispatch by the same test, a second `spec-cycle` included; why it is drawn so wide, where
    `one_tier_cycle_a_batch` holds subagents too, is not recorded.
  - A prompt naming no feature passes, the guard having no feature to compare; why it is not refused instead is not recorded.
  - The session's drafters alone are seen. Another session's are not, nor is a resume addressed by a name and not an id; why is not
    recorded.
- Neither holds a session the lane's runner or another session started, since the guard they stand in is the coordinating session's.
