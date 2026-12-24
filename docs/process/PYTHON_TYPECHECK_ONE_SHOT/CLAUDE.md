Retired: the Python engine's type check ran once and exited, so no checker stayed resident.

Nothing here is in force. The rules are kept as they stood from 2026-08-28 to 2026-11-10, over the Python map engine, since deleted.

- `check_one_shot`: `make quick`, `make typecheck` and `make done` each checked the types by one cold run of pyrefly over the whole
  engine, about 0.6 s when it was chosen (measured), and it exited. No daemon was started, so nothing stayed in
  memory and nothing had to be swept. Nothing refused a resident checker: the rule was held only by the Makefile's one command for
  the check and a comment there against bringing a daemon back. It had no escape. Instead: run `make typecheck`, the cold run.
- `planted_error_fails`: a type error failed the target, and a test planted one to prove that it did. No escape for the target.
  Instead: mend the type, or, where the checker itself was wrong, put `# pyrefly: ignore[<rule>]` with its reason on that line; one no
  longer needed was an error too.
