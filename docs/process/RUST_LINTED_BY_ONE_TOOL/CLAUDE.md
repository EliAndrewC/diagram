Rust is checked by one linter and one formatter, and an exception to them gives its reason and ends with its need

- `one_tool_each`: clippy is the only linter and rustfmt the only formatter. Their settings are in git: the `[workspace.lints]` of
  `rust/Cargo.toml` and the root `clippy.toml`.
- `expect_not_allow`: an exception is written `#[expect(<lint>, reason = "...")]`, not `#[allow(...)]`.

**Refused** by the lint: an exception of either form with no reason. No escape. Instead: write the reason.

**Asked, not refused**, so there is no escape:

- `exception_questioned`: question 1 of `docs/process/rust-code.md` asks both of new code. Nothing refuses an `allow` that gives its
  reason, or a second linter.
