A decision is written down where it is made, an option declined or a limit accepted as much as one adopted

- `accepted_limit_recorded`: a flaw looked at and left on purpose is recorded where the next reader meets it: what was accepted, what
  it costs in terms a reader can see, which alternatives were priced, and who chose.
- `declined_recorded`: an option declined is recorded as one adopted is: the question, the measurement with its date and command, the
  alternatives, and what would reopen it.
- `same_landing`: the record lands with the work or the measurement it decides, never later.
- `agreed_rule_carried_through`: when a rule is agreed with the GM, every place it reaches is searched for, and the rule's `history.md` entry
  says what became of each: changed, filed as a task, or kept as an exception. An exception kept then, or found later in any work, is told
  to the GM with its reason and its cost. A comment in the code does not tell him.
- `outside_practice_dated`: where a choice rests on how others do it, its entry says when that was looked up, what was found and how
  sure we are, in a line or two. Whoever weighs the question again reads it first, and searches again only where it may have changed.

These five are kept by hand and have no escape. Nothing refuses a breach but `measurement_named`, for what it sees.

**Refused:**

- `measurement_named`: a push whose delta saves a measurement, whichever decision, feature or standalone task it stands with, that no decision and
  no audit entry names. A folder moved whole saves none. Instead: write the entry, adopted, declined or left for more data, naming its path. **Escape**: `AUDIT_ENTRY_OK="<reason>"`,
  two words and eight characters or more (`GUARD_ESCAPE_STATES_REASON.reason_floor`, a ruling). The entry stays owed under `same_landing`.
- `changed_exit_cites_rule`: a refusal or numeric setting of the tooling (`rust/gate/` and `rust/guard/` outside tests, the root
  `Makefile`, `scripts/`) that a change adds or alters, citing its decision by name alone.
  `check process-idents --delta` refuses it. Instead: cite `<IDENT>.<rule>` above it, a rule on that decision's card, a new one added
  there first. No escape.
- `changed_rule_in_same_hand_in`: a hand-in that adds, alters or removes such a refusal or setting while its decision's `history.md`
  does not change with it, naming the task. Instead: write the entry, and the rule on the card where it moved. **Escape**: where no
  rule's behavior changed, a line of the message, `Rule unchanged: <IDENT> - <why>`, the why held to the same floor.
