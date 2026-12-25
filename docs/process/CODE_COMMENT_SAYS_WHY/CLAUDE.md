A Rust comment says why the code is as it is, not how it came to be, and is written in one form, plain `//`

It holds for every comment of every `.rs` file, the tests' included; the scripts saved under `docs/records/measurements/` are outside
`why_never_history` alone. Whole standard, case by case: `specs/505-code-comments/spec.md`, "The standard".

- `why_never_history`: a comment says why the code exists or what would surprise its next reader. It does not restate the code, tell how
  the code came to be (a task, a date, a commit, code removed or moved) or name a person. No check asks it; the writer holds to it.
  - A past failure that explains the code is kept as its lesson, in one sentence; a figure keeps what it rests on, or says it is a guess.
  - A reason is never dropped with the history around it: it stays as a sentence, or moves to the process decision the code cites.
  - `PROCESS:`, `Research:` and `Asserts` lines, and every other marker a tool reads, stay as they are.
- `one_comment_form`: an item's doc is the `//` run directly above it, a module's header the file's top `//` block with a blank line
  after it. `make builder-checks` refuses a `///` or `//!` on a line the change wrote; one it found, or one inside a string, passes.
  Instead: `make comment-form-fix` rewrites exactly those lines (`ALL=1`, every `.rs` file under `rust/`). No escape.
- `no_doctest`: every test is a `#[test]`; no run asks cargo for a doctest, so one written would never run. One in `///` or
  `//!` is refused by `one_comment_form`; one in `/** */` or `#[doc]` passes unseen.
