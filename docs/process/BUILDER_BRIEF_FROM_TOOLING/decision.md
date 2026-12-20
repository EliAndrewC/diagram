# BUILDER_BRIEF_FROM_TOOLING: a builder is dispatched with the block the tooling made

## The decision

A builder is dispatched with the block `make builder-brief` made, which sizes the brief, takes its pool tree and prints the standing block under its marker line; an ad-hoc dispatch naming a pool tree without that marker, or with a marker the sizing rules or the pool do not bear out, is refused, naming the command.

Label `RULED`: the GM, 2026-11-26, asked that the instructions for kicking off builders be put in the right place. The record of his words: `specs/451-time-retro-and-efficiency/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| a builder is dispatched with the block the tooling made (feature 451 T334; the GM 2026-11-26: "I just want to make sure that we're putting the instructions in the right place", after the session broke the brief's sizing rules five times in a day with nothing refusing - T285, T298, T316, T308 at the 300k cap, T315 at 308k): `make builder-brief T= F= KIND=fix\|measurement\|build-half\|closing-half` sizes the brief (at most three jobs, a measurement's `MEASURES` at most six - a GUESS knob - and a new mechanism never one `fix`), takes the pool tree and prints the standing block, its first line the marker `BUILDER-BRIEF <feature> <task> KIND= JOBS= TREE=` (a bundle `T=a,b`, one builder in one tree, is briefed as one where `make builder-tree T=a,b` hands the tree out, the marker naming both); an ad-hoc `Agent` dispatch whose prompt names a pool tree is refused without that line, with a marker of an unknown kind, of more than three jobs or of a tree the pool does not hold for its task (every task of a bundle), or a `KIND=measurement` brief with a `Job <n>` line that orders a fix - each naming the command; a defined agent, the claims round and a mention pass; escape a prompt line `BUILDER_BRIEF_OK: <reason>` | [`rust/guard/session/src/guards/builder_brief_hooks.rs`](../../../rust/guard/session/src/guards/builder_brief_hooks.rs), [`rust/gate/crates/task_brief/src/builder_brief.rs`](../../../rust/gate/crates/task_brief/src/builder_brief.rs), the marker `rust/guard/shared/lane/src/builder_brief.rs`; `tests/hooks/test-builder-brief-hooks.sh` (27 cases); `docs/process/audits/builder-brief-command.md` |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `MEASURES_MAX` (shared `builder_brief.rs`) | 6 | GUESS (451 T315) | the hand-off rate of the first measurement builders it sizes (`docs/process/audits/builder-brief-command.md`) |
