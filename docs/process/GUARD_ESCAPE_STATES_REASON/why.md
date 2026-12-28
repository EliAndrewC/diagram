An escape is a guard's own admission that it can be wrong. Whether the escapes are being used as meant, or the guard needs changing, can
only be judged later from what each session said at the time, so an escape with no reason, or with no record, is worth nothing to
that reading.

- **`reason_floor`: refused, where other mistakes are corrected for the session.** A guard that can write the right command does so. Here the
  missing part is the session's own reason, which no tool can supply. Refused, write the reason where the token stands and run the
  command again; with no reason to give, do what the guard asked in the first place.
  - Two words and eight characters are a ruling, not a measured value. They turn away `ok` and `yes` and let a true short reason such as
    `CI is down` through. The floor asks for effort, not quality: no tool can grade a reason, and the reader of the log does.
  - In the shared floor a hyphen or a slash parts two words, so `read-only` passes. No source says why. One at either end also counts
    as parting a word, so `required-` passes.
  - Every reader asks the one shared floor. Eight files kept a copy that split on whitespace alone, so one reason passed one guard
    and was refused by the next. The scan `escape-records` now names a file that counts words or characters for itself.
  - A form such as `<reason: 2+ words, 8+ characters>` has the words and the length, and says nothing. A page edit that quoted one was let past the
    freeze twice on 2026-12-26. Of the 35,538 escapes logged from 2026-12-01 to 12-28, no true reason opened with `<`.
  - A decision may ask more of its own token, as `docs/process/FILE_LINE_CAP/` does, and never less. What each token opens, and for
    which cases, is the decision's whose guard reads it.
  - The code falls short of the rule. `ESCALATION_OK` in an agent's prompt passes with no reason. `CHECK_ORDER_OK`, `AGENT_PREFIX_OK`, `WAVE_OK`, `GP_OK` and a file's own
    `CONFLICT_MARKERS_OK` are asked for two words and not for the eight characters.
    `make land` takes any `ARBITER_OK`, a single word too, and logs none.
  - In a command, words after a bare token are a reason only in a comment. Elsewhere they are the command's own, so
    `make done GATE_OK && git push` and `make done GATE_OK -j 4` are refused. After `=` the reason is the value as the
    shell ends it, at its closing quote or first unquoted blank. After `:` outside a comment it ends at an unquoted shell operator.
- **`escape_recorded`: the reason is what is recorded, not only the command.** The later reader is judging reasons.
  - An escape a hook takes goes to the guard log. One a gate or a `make` recipe takes goes there too, and some go also to the bypass
    records. `make audit` prints the newest 8 with their reasons (a GUESS: no source gives a reason for the number); a feature with
    more reads the rest with `make guard-log EVENT=escaped`, which lists every one.
  - What else an entry holds is `docs/process/GUARD_FIRINGS_LOGGED/`'s.
  - The check is the scan `escape-records` of `make static`. A file that reads a token records it, or carries a mark that says
    where the record is: a comment at the code, which moves and goes with it. The reasons stood in a table until 2026-12-28, and moved code left it stale. What the scan does not see is in the header of `rust/gate/crates/checks/src/checks/documents/escape_records.rs`.
  - That an entry names its rule, and that a guard's tests write to a log of their own, are `GUARD_FIRINGS_LOGGED`'s rules
    (`rule_named`, `suites_log_apart`).
  - The code falls short here too. `ESCALATION_OK` in a prompt is logged without what the session said.
    `GATE_RED_OK`, `GLYPH_DUE_OK` and `REVIEW_PREREQ_OK` keep their reason in the bypass records but not in the guard log.
    `WAKE_OK`, `GP_OK` and `AGENT_PREFIX_OK` are logged without theirs.
- **`used_not_mentioned`: a session that looks up how an escape works must not take it by looking.** Some guards clear their state when they are
  escaped, so a mention taken as a use would switch such a guard off and log a false escape.
  - An assignment written before a search command (`<TOKEN>="<why>" grep ...`) is a use, since that is the form the refusals print.
    The words searched for, and the value given to another variable, are mentions.
  - In the text of an edit the token is a marker meant to stand there, so finding it is finding its use. An environment variable is not
    set by being named. The rule therefore covers commands alone.
  - A token is read by its whole name, so `REVIEW_GATE_OK` does not pass for `GATE_OK`: each was given its reason for its own guard.
  - The reason is read where the token is used, so a mention never supplies the reason of a later bare token. Of several uses in one
    command, the first with a sound reason is taken.
- **`prompt_excepted`: a prompt is prose, with no command grammar to tell a use from a mention.** The reader for commands also blanks quoted
  text, which would break the `<TOKEN>="<why>"` form. The cost is known: a prompt that only mentions the token can pass. The reason is still
  owed, since how a token is found says nothing about whether it must be explained.
- **`record_read_at_close`: a record nobody reads settles nothing.** The reading stands here because this decision owns the record being
  read. The cases were written for the bypass of the reference gate, which runs the reference map alone first, about a minute's work,
  and stops the dearer runs while that map is red. Each justified case is one where that cheaper run cannot answer the question: the
  reference map is expected to fail while it is being worked on, a bisection needs the whole suite's verdict on a tree known to be
  red, and a check that fires only on another map never fires on the reference map (the Makefile's comment at commit 7b448f78a6).
  The rule covers diagram features, and no source says why it stops there.
