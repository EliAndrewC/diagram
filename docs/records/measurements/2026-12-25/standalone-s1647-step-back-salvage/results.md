# What of the hourly step-back is live, and what the process reviewer could use (S1647, 2026-12-25)

Read at `9ef2403ec2`, in the code and the tracked `arbiter.jsonl` files. Nothing was changed. Counts: `bash count.sh`, printed in `counts.txt`.

## Why it was switched off

The GM, 2026-11-26 (RN-002, `F503/rulings-2026-11-26.md`): "if it saw that a particular change would have caused one specific task to save
a minute or two, then it would implement that change even if that change on net was going to reduce the overall throughput of tasks".

The rulings are consistent with that. All 77 were counted by field; the opening words of the 50 fixes and of the 5
`change-route` rulings were read, the other rulings not.

- 77 hours were ruled, 2026-10-13 to 2026-10-21, across 18 features, 38 of them on feature 385: 72 `continue`, 5 `change-route`.
- 50 of the 77 asked for a tooling fix, and 48 of the 50 were made, 2 declined. 1 of the 50 gives a cost in minutes (`fix_minutes`, a field
  added near the end).
- 11 of the 50 fixes were to the step-back itself, its clock or its bundle: 374@2, 383@1, 385@4, 385@7, 385@10, 385@16, 391@2, 395@2,
  396@1, 397@1, 397@2 (sorted by hand from each fix's opening words).
- 25 put a question to the GM.
- Whether the 48 fixes helped on net was not measured. `make fix-yield F=<feature>` reads that, and it stays.

## What runs today, the switch being off

| part | what it does today |
|---|---|
| `checkpoint due`, asked by `pair_hooks.rs` | at every agent dispatch and gate, one process that reads the switch and answers "not due"; at a dispatch it also writes `.git/checkpoint-admitted`, which only the step-back reads |
| `checkpoint::hold`, asked by `make tick` | reads the switch and returns nothing |
| `current_key` | **not live**, though this task's title says so: its one caller is `undispatched`, reached only with the switch on |
| `close_checkpoint` | runs only as an `hour:` ruling is recorded; none has been since 2026-10-21 |
| `make step-back` | refuses, saying it is suspended; with `TRIGGER=` it still replays a given hour |
| `stepback_bundle::lines` | **live**: `make fix-yield` reads its JSONL files through it (a wrapper of `each_object`) |
| the rest of `stepback_bundle.rs` and `words.rs` | runs only for `make step-back` |

A dispatch waits for that process. A sibling that also stops at the switch, `reviews checkpoint hold`, took 13.4 ms at the median of 11 runs
(9.5 to 20.7 ms) on the b3 tree's build of 2026-12-23; `due` itself and the wrapper round it were not timed. So speed is no reason to delete it.

## What the process reviewer could use

| part | worth it? | why |
|---|---|---|
| `words.rs`: a session's replies, commands and edits in a window, refused calls marked, commands cut before words | yes, if the reviewer reads sessions | a search of the measure crates found no other tool that condenses a transcript to what was said and done; 318 lines |
| `sessions_of`, `records_of`, `silent_minutes`: every session of a feature in a window, and the minutes none covers | with `words.rs` | the bundle first read one session and missed the rest (fixes 395@2, 385@16) |
| the bar: a fix needs a measured 10 minutes of session time or a defect on main, and removing is preferred to adding | yes, as a rule | set on 2026-10-19 after 49 of the first 60 hours named a fix. `.claude/agents/round-arbiter.md` holds the 10 minutes too; the preference and the count stand only in `round-arbiter-hour.md` |
| the 77 rulings | yes, as examples | they stay in `arbiter.jsonl` whatever is deleted. The hours cannot be replayed from `~/.claude/projects`, whose oldest transcript is of 2026-12-15 |
| `time.md`, `dispatches.md`, `refusals.md` | no | `make where-time`, `make review-yield` and `make guard-log` report the same subjects |
| `fix-yield.md` | nothing to do | it is `make fix-yield`, which stays |
| the hourly clock, the refusals, the tick's hold, the switch | no | the GM wants looks after an amount of work or some days, asked by a make target, not a stop each hour (RN-002) |
| the four questions | no | they judge one session's hour; none asks what a change does to the throughput of all tasks, the fault he named |

**The finding:** one piece of code (`words.rs` with its session gathering) and one rule (the bar) are worth taking. The reviewer does not
exist yet, so whether it reads transcripts is undecided. Git keeps the code at `9ef2403ec2`, so deleting it now loses nothing.

## What a deletion takes out (S1651)

Goes:

- `checkpoint.rs` (655 lines), `stepback_bundle.rs` (696), `words.rs` (318) and their tests (605, 527, 199): 3,000 lines.
- What only they use: `Readings::key`, `time_kind::waited`, the `step-back` row of `time_kind.rs`'s reports.
- Their callers: `pair_hooks.rs` (the ask and its cases), `refusal.rs` in `task_tick`, `arbiter.rs` (`HOUR_RULINGS`, `HOUR_TRIGGER`,
  `close_checkpoint`), the `hour:` triggers of `plan/approach.rs`, the two command tables (`measure.rs`, `programs/reviews`), and
  `checkpoint-admitted` in `cutover.rs`.
- `make step-back`, `step-back-on`, `step-back-off`; `docs/settings/step-back.json`; `round-arbiter-hour.md` and the hour trigger in
  `round-arbiter.md`; the paragraph in `reviews/part-1.md`; the decision `SESSION_STEPS_BACK_HOURLY`, and the words on it in
  `MISSING_SETTINGS_RECORD_SAID`, `GLYPH_CHECK_HOURLY` and `REVIEW_ON_GREEN_GATE`.

Stays:

- `make fix-yield` (with `lines` moved into it), `make turn-time`, `GLYPH_HOUR_S` and the glyph check's hour, the round arbiter's other
  triggers, `settings::missing` for its other readers, the past `hour:` rows and every reader of them.
- The bar's two missing parts move to `.claude/agents/round-arbiter.md` first.

This list is from a search by name, and nothing was compiled: the dead-code check of the deletion settles it. S29 (the reason floor) edits
`make step-back-on/off`, and S1000 and S1175 mention the step-back: each loses that part if this goes.

## The question, drafted for the GM

> The old hourly reviewer is still in the code, switched off since October 21. Shall we delete it?
>
> I looked for anything the new process reviewer could use. One piece of code is worth copying: it boils a session down to what it said
> and did. One rule is too: a fix has to have cost at least ten measured minutes, and removing something beats adding something. I would
> move the rule somewhere it stays, and note where git keeps the code.
>
> I recommend deleting it. The alternative is to keep it switched off until the new reviewer is designed.
