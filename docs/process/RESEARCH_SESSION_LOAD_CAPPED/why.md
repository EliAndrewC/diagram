Every turn of a session reads again all that came before it, so a long session costs far more than two short ones that do the same work.

- **`two_sessions`: the checks need the page and not the search that led to it.** In the sessions measured, the main one was 87% of all that was read
  and ended at 324,000 tokens a turn.
- **`files_by_line`: such a file grows with every session, and each needs a line or two of it.** They had been read whole more than
  a thousand times.
- **`four_questions`: the count of turns is what the cost follows** (r = 0.92), and write sessions had a median of 74. The measurement shows that
  fewer is cheaper; that the line stands at four is a guess.
- **`ten_keys`: how many sources a question needs is not known until it is written**, so this cap is asked when a key is taken and the other of the
  brief. Ten is a guess too.
