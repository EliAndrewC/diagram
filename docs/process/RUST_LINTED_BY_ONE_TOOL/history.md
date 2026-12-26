## Gathered from habit into a rule (2026-12-19, 496 T09)

- **Weighed**: in no source found: feature 496 T09 wrote both rules into the Rust guide and set no other tool beside them.
- **Taken**: `one_tool_each` and `expect_not_allow`.
- **Reopens**: a fault that reached develop and that another linter would have named.

## A line of the engine's guide, or a decision (2026-12-26, 503 T66)

- **Weighed**: `COVERAGE_FLOOR_FULL`, which rules what is marked out of a count and not how a lint is excused;
  `GUARD_ESCAPE_STATES_REASON`, whose escapes are a guard's; and a decision of its own.
- **Taken**: its own, `exception_questioned` with it: none of the two states the rule or would be weighed again with it.
- **Reopens**: a lint that refuses an `allow` where an `expect` would do.
- **Measurements**: the first count
  - `2026-12-26T10-05-54Z`: 698 lines hold an `expect` and 42 an `allow`
