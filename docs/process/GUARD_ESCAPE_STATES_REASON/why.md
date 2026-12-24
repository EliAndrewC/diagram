An escape is a guard's own admission that it can be wrong. Whether the escapes are being used as meant, or the guard needs changing, can
only be judged later from what each session said at the time, so an escape with no reason, or with no record, is worth nothing to
that reading.

- **`reason_floor`: refused, where other mistakes are corrected for the session.** A guard that can write the right command does so. Here the
  missing part is the session's own reason, which no tool can supply. Refused, write the reason where the token stands and run the
  command again; with no reason to give, do what the guard asked in the first place.
  - Two words and eight characters are a ruling, not a measured value. They turn away `ok` and `yes` and let a true short reason such as
    `CI is down` through. The floor asks for effort, not quality: no tool can grade a reason, and the reader of the log does.
  - A hyphen or a slash parts two words, so `read-only` passes. No source says why.
  - A decision may ask more of its own token, as `docs/process/FILE_LINE_CAP/` does. What each token opens, and for which cases, is
    the decision's whose guard reads it.
  - The code falls short of the rule. `PAIR_OK` in an agent's prompt passes with no reason, and so does
    `ESCALATION_OK`. `EXPEDITE_OK` and `CHECK_ORDER_OK` are asked for two words and not for the eight characters.
- **`escape_recorded`: the reason is what is recorded, not only the command.** The later reader is judging reasons. The rule is held to each
  branch and not to each token, because one token can be read in two places and be recorded in only one.
  - An escape a hook takes goes to the guard log. One a gate or a `make` recipe takes goes there too, and some go also to the bypass
    records. `make audit` prints the newest eight with their reasons, and `make guard-log EVENT=escaped` lists every one.
  - What else an entry holds is `docs/process/GUARD_FIRINGS_LOGGED/`'s.
  - No check now finds a branch that records nothing. The test that did was in Python and went with the Python tests.
  - The code falls short here too. `PAIR_OK` and `ESCALATION_OK` in a prompt are logged without what the session said.
    `GATE_RED_OK`, `GLYPH_DUE_OK` and `REVIEW_PREREQ_OK` keep their reason in the bypass records but not in the guard log.
    `CHECK_ORDER_OK`'s reason goes into the bundle's manifest alone, and `EXPEDITE_OK`'s into the line the push prints.
- **`used_not_mentioned`: a session that looks up how an escape works must not take it by looking.** Some guards clear their state when they are
  escaped, so a search for the token used to switch such a guard off for the next command, and to count as an escape in the log.
  - An assignment written before a search command (`<TOKEN>="<why>" grep ...`) is a use, since that is the form the refusals print.
    The words searched for, and the value given to another variable, are mentions.
  - In the text of an edit the token is a marker meant to stand there, so finding it is finding its use. An environment variable is not
    set by being named. The rule therefore covers commands alone.
  - A token's letters inside a longer token are read as the token, so `REVIEW_GATE_OK` passes for `GATE_OK`. That is a fault of the
    code.
- **`prompt_excepted`: a prompt is prose, with no command grammar to tell a use from a mention.** The reader for commands also blanks quoted
  text, which would break the `<TOKEN>="<why>"` form. The cost is known: a prompt that only mentions the token can pass. The reason is still
  owed, since how a token is found says nothing about whether it must be explained.
- **`record_read_at_close`: a record nobody reads settles nothing.** The three justified cases are those where the cheaper run cannot
  answer the question. The rule covers diagram features, and no source says why it stops there.
