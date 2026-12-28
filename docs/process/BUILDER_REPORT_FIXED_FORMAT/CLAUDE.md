A builder reports in fixed fields to a file, and its final message is that file's three-line headline

- `fields_fixed`: the report holds the fields of the form `scripts/gates/builder-green.sh` prints, in that order, a field with nothing to
  say written `none`.
- `unused_left_out`: what the coordinating session never goes on to use is not in it: the list of changed paths, a check that simply
  passed, how to test, the plan section told again.
- `unbuilt_named`: each part of the task line that was not built is named in it, with the task that holds it or why it was dropped.
- `small_change_three_lines`: the report on a change under ten code lines is three lines: the state, what was not built or was found and
  filed, and what the session must do.
- `written_with_hand_in`: the text goes to a scratch file in a call of its own, in the same message as the hand-in's, whose command copies it
  into place after `&&`: a refusal leaves the text standing, and the report stands only where the work was handed in.
  Where a document was written or a task filed since the last green, that call opens with `make builder-checks &&`.
  Nothing is added to it afterwards: the commit is in the final message alone.
- `headline_only`: the final message is three lines - the state, the one thing the session must do or `nothing owed`, and the
  file's path. The session opens the file only where the headline flags a need.
- `caps_held`: `BUILT` has at most 8 bullets of 400 characters, and only the first table is given whole. The caps are guesses.

**Held by** the builder reading the form each kept green of its checks prints (S2531); no guard refuses a report, so there is no escape. A builder whose brief
needs a second table whole says so in the brief's words.
