While a part of a project's work is on hold, the checks of the other work leave out the code that serves that part alone

The project keeps a switch for the part, `on` or `off`, and names the crates and the steps that serve nothing else, in a decision of its own.

- `held_code_left_out`: at `off`, every run of the Rust checks (format, lint, dead code, tests, coverage) leaves those crates out, named in
  `CRATE=` or not: a builder's, promotion's and validation's.
- `held_steps_skipped`: at `off`, a step that builds or runs those crates' programs is skipped.
- `shared_code_kept`: a crate that the other work builds on or runs is never left out, though the part on hold uses it too.
- `text_still_checked`: an edit of the text of a crate left out still meets the checks that only read it, house style and the citations.
- `skip_named`: each skip prints one line: what was skipped, the switch, and the command that turns it on.
- `no_record_is_on`: where the record does not give the switch, or cannot be read, it counts as `on`.

A command run by hand for the part itself asks no switch. Nothing is refused, so there is no escape. Instead: the command that the skip's
line names turns the switch on, which restores every check.
