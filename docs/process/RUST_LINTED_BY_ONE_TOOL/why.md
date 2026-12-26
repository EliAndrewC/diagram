- **`one_tool_each`: two linters disagree**, and each keeps settings and exceptions of its own to be learned and kept in step.
- **`expect_not_allow`: an `expect` fails once the lint no longer fires there**, so the exception goes with its need. An `allow` stays
  for ever, and hides the next fault of its kind.
- **`exception_questioned`: an `allow` still has a use**, where a lint fires in one build and not in another, and an `expect` would fail
  in the second. So it is asked.
