# GUARD_MESSAGE_TERSE: a guard's message keeps within a length budget, a long list capped

## The decision

A guard's notice, refusal or block keeps within a length budget in characters, since a notice is read on every call it rides, and a list inside one shows a few items and then how many more, so the message says what its reader needs and no more (451 T170).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `SHOWN` (shared `listed.rs`) | 2 items | GUESS (451 T170) | what a session does with a capped list's rest; the refusals' lengths at their worst case |
| `NOTICE_BUDGET` (guard `suite_tools/messages.rs`) | 900 characters | GUESS (451 T170) | the wordings `make hooks-test HOOKS_ALL=1` renders (longest notice 838 on 2026-11-23; p90 675) |
