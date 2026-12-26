## A pause at each stage, or straight through (2026-08-15 and 2026-10-04)

- **Weighed**: the GM's approval asked between a feature's stages and at each trouble met, against running to the landing.
- **Taken**: `run_to_landing`, `blocked_part_passed`, `stop_on_evidence` and `costly_guess_asked`. The GM ruled it; his words of
  2026-10-04 are in `specs/503-top-level-tidy/rulings-2026-10-04.md`. Those of 2026-08-15 are given by `docs/process/feature-work/part-1.md`
  in its own words, and no record of his was found for them.
- **Taken**: the extra review rounds he then approved in advance are now the round arbiter's, `ROUND_ARBITER_RULES_AT_TRIPWIRE` (379).
- **Reopens**: a feature run to its landing that the GM then has undone because a question was not asked.

## Which way to go on, asked or taken (2026-08-23)

- **Weighed**: a session that could go on stopping to offer the GM a choice, against taking the way that fixes the thing and makes it work.
- **Taken**: `run_to_landing`: where one of the choices is to fix it, that is the one. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-08-23.md`.
- **Reopens**: a fix so taken that the GM would have had left alone.

## A set-down whenever the session judged it, or held under the cap (2026-10-23, 405)

- **Weighed**: a set-down taken at the session's own word, against one refused while there is usage left.
- **Taken**: `set_down_held`: on 2026-10-23 a run set 405 down at 69% of an 80% cap and ended on a question at 1:53 in the morning. The
  head of `rust/gate/crates/task_tick/src/set_down.rs` records the GM's words of that day.
- **Rejected**: no way through at all: the arbiter may rule a feature set down, and the escape is for the cap's own wind-down.
- **Reopens**: `SET_DOWN_OK` given for more than 5 of the last 50 landed tasks (a GUESS).

## A passage of the workflow document, or a decision (2026-12-22, 503 T42)

- **Weighed**: the rule left in `docs/process/feature-work/part-1.md`, against a decision that the refusal cites.
- **Taken**: a decision (503 request.md, 2026-12-22, about 10:45 AM). The GM ruled that rulings on how the project works are kept as process
  decisions, where their source, reasons and history are, and not apart from them.
- **Reopens**: the GM present at each stage, and asking to be asked.
- **Measurements**: how often a feature was set down
  - `2026-12-22T22-18-38Z`: 75 set-downs recorded, the last on 2026-12-20, for the soft cap

## A switched-off cap read as 90%, or as no cap (2026-12-26, S1228)

- **Weighed**: a first attempt at this trouble. An account whose soft cap is off held to the default of 90%, or never at its cap.
- **Taken**: `set_down_held` holds such an account at any figure, as the user's hook, `usage_cap.py`, reads `off`: no cap. Read as 90%, a
  set-down passed above it as if the cap were reached.
- **Reopens**: a session with its cap off and its week's usage spent that is refused a set-down.
