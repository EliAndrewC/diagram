A number in the tooling is easily changed by someone who never learns that a decision set it, and a decision's file easily goes on stating
a number the code has left. A marker beside the number, and the number's place in the decision's file, let a tool compare the two.

- `new_setting_cites`: `GUESS` and `NONE` stand beside an ident so that a setting with no decision can say so and pass. No tool judges
  whether either is true, since it cannot tell which numbers were decided. A reader of the change sees the marker, and the `process-drift`
  agent judges it.
  - It reads a number whatever its type, since a duration or a product of two numbers is a setting as much as a plain integer is.
  - In shell it reads only a whole line or a default, because `NAME=<number>` elsewhere on a line is mostly a switch for one command, or
    help text. A real setting written so is missed.
  - A setting that holds no number, such as a text or a switch, is not read. No source says why the line was drawn there.
  - A marker in the middle of a comment's sentence does not count; the refusal names its line and says where to move it.
- `old_settings_baseline_shrinks`: the list lets the rule bind new and changed code at once, while old code is brought in as it is touched.
  - A line holds the setting's file, name and whole number expression, never its line number, so an edit elsewhere in the file costs
    nothing and any change of the number ends the excuse.
  - A move or a rename chooses no number, so it owes no marker. Where more settings could be the moved one than there are lines, the
    longest-standing keep them, so that the refusal names the new setting.
  - One line may be added: where the check itself comes to read a setting it had missed, and that setting stood unmarked at the merge base.
- `stated_value_matches_code`: it compares only an `at` that names a setting as `new_setting_cites` defines one. A function, a value in a JSON file and
  a name no longer in its file are passed over, so a setting renamed in the code leaves its decision's value unchecked, with no refusal.
