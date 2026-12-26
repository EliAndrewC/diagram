A research session takes a few questions and ends, and the next starts fresh from a written brief

- `two_sessions`: a page is worked in two fresh sessions: one searches, reads and writes; the next checks and applies the findings, all of them in one
  turn. Their briefs and the handoff between them carry what the next must know. `make page-session BRIEF="<1> <2>"` runs them in order.
- `files_by_line`: files that sessions share, of claims, handoffs and checks, are read and written by the line, never whole.

**Refused:**

- `four_questions`: a brief that gives a write session more than four questions (a GUESS), or none. Instead: split it as the refusal says.
  A brief that is no group's writing says so, `<!-- page-load: kind=<kind> -->`, and is not counted. **Escape**: `WRITE_CAP_OK='<reason>'`.
- `ten_keys`: a write session's eleventh new registry key (ten, a GUESS). Instead: finish the question in hand, write the rest to `$L7R_CONTINUE` as a brief,
  commit and stop; it runs next. **Escape**: `KEY_CAP_OK='<reason>'`.

Either escape is logged, and is for a larger load taken on purpose. The brief's `Blocks:` line is `GATE_TIME_ATTRIBUTED.research_waiter_named`'s.
