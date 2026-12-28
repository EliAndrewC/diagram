A guard's escape states its reason, and every use is recorded

- `reason_floor`: a token that lets work past a guard is taken only with a reason of at least two words and eight characters. A bare
  token, or one with a shorter reason, is refused, and so is one whose reason opens with `<`, a refusal's own form with nobody's words in
  it. In a prompt, a message or an edit, such a form is passed over for a reason given after it. The refusal names the token and the floor, and the guards' shared refusal also
  prints the form to use. This holds for every kind of token: in a command, `<TOKEN>="<why>" <command>` or
  `<command>  # <TOKEN>: <why>` (the colon may be a space); in the text of an edit; in an environment or `make` variable, whose value
  is the reason; and in an agent's prompt.
- `escape_recorded`: the record of an escape holds its reason, whether a guard, a gate or a `make` recipe took it. That a guard's
  branch writes an entry at all is `GUARD_FIRINGS_LOGGED.act_logged`'s. A check holds every place a token is let through to its record. A place
  whose record is written elsewhere, or under a rule of another name, says so in a comment line directly above its code, one of the
  marks that `escape_records.rs` lists; one left where the code no longer is, is refused.
- `used_not_mentioned`: in a command, a token escapes only where it is used as an escape. One that is searched for, quoted (as in a
  commit message), written in a heredoc or listed in a `for` loop is a mention: it opens nothing, resets no counter and deletes no
  state file.
- `prompt_excepted`: an agent's prompt is the one exception to `used_not_mentioned`. A token anywhere in it counts as used, and still
  owes its reason.
- `record_read_at_close`: every diagram feature, at its close, reads the bypasses logged while it ran (`make audit`) and says in its own
  files whether each was justified. Justified: the reference map is itself being worked on, a tree known to be red is being bisected,
  or the check fires only on another map. Not justified: wanting to see everything, or impatience. No check asks for it.

None of these rules has an escape of its own.
