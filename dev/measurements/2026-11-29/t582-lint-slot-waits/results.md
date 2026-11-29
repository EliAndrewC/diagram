# 462 T582: slot waits inside the builders' lint, on 2026-11-29's records

Measured 2026-11-29, 23:00-23:20 UTC, from the pool tree `diagram-backlog-b1` (no source file changed).

**Verdict: build nothing.** The waits T582 was filed for (2026-11-28: 36 of 63 slot waits of `make builder-checks` inside a
lint line, 18.5 min) are down to 19 in `make builder-checks` and 2 in `make crate-checks`, 6.6 min, in the pool trees on
2026-11-29, and every one of them lies in a lint that T583 took out of the builder's tier: it ran only because the builder
asked for it with `BUILDER_LINT=1` (filed as T613). The lever the task line names - a check-mode pass in the small lane
whatever it compiles - would save at most those 6.6 min and the landing tier's 3.1 min and the rest's 1.0 a day, and its memory premise is not
measured (below).

## Method

The `Phase` lines of `/diagram/.clones/diagram-backlog/.git/l7r-events/*.jsonl` whose `t0` falls on 2026-11-29 (00:00Z to
23:07Z, every one after T583 landed at 2026-11-28 23:35Z), steps `lint`, `slot-wait`, `slot-tell`, `slot-small`, `build`,
`test` (`t582-day.jsonl`, made in a scratch directory with `grep -a '"ev":"Phase"' | grep -a -e '"step":"<step>"' ... | grep -a
'"t0":"2026-11-29'`). `t582-why.py` puts each `slot-wait` line inside the `lint` line of the same tree whose span holds it
(T579's method), calls it a lane wait where a `slot-small` line ends within a second of it, and for each wide wait names the
pass's tellings (`slot-tell` code 0 alone, 1 wide) and the same tree's previous lint of the crate (its code, how long before).
Its output is `t582-why.txt`; `t582-overlap.py` is the same overlap from a given instant, by `make` and tree.

## Figures

| what (pool trees unless named) | lint lines | waits inside | minutes |
|---|---|---|---|
| `builder-checks` | 212 (67.2 min, 66 red) | 19 | 6.4 |
| `crate-checks` | 51 | 2 | 0.2 |
| `rust-lint`, `done` | 173 | 3 | 1.0 |
| the lane's `done` and `land` (`diagram-backlog-land`) | 361 | 10 | 3.1 |
| the clone's own `builder-checks` | 16 | 1 | 0.0 |

`make task-time SINCE=24h`: `waiting on a build slot` 37.6 min, 1.0% of the tasks' side's working minutes, 20.6 blocking.

- **Every wait inside a lint was a WIDE pass's**: 0 lane waits. Inside `builder-checks` lint lines, 147 tellings were alone and
  398 wide (73%); every `done` and `land` pass, any tree, 57 alone and 1,735 wide.
- **Why the waited passes were wide** (21 in the builders' checks): 6 were the first lint of that crate in the tree that day
  (no key: T602, T566, T48, T37, T65, T05 - the pre-warm keys only the crates it warms); 2 followed a red lint of the same crate
  59 and 82 s before (T44, T61: lint.rs's "a red wide pass keeps every later pass wide"); the other 13 followed a green lint of
  the crate 3 minutes to 12 hours before, so a file the key holds moved between them - a dependency's edit, or a handout or
  carry bringing commits (the key's times, `kept/alone.rs` test 2).
- **Who ran those lints**: 57 of the 111 tasks that ran `make builder-checks` in a pool tree ran its lint too, by
  `BUILDER_LINT=1` - the knob the check's own notice line offers. With T583 kept, none of the 19 waits would be.

## The lever priced: a check-mode pass in the lane whatever it compiles

Not supported. The task line's "0.2 to 0.4 GiB resident" is T579's `maxrss` (`t579-trial.log`): `/usr/bin/time`'s peak of the
LARGEST ONE PROCESS, at `CARGO_BUILD_JOBS=6` - a cold pass of `lane` and its 13 members built 32 units, 403 MB in one
`clippy-driver`, not the sum of the drivers running at once. The lane is sized by the sum (1.6 GiB of room beside two wide
builds, `slot.rs`), and `-j` is 22 in the checks; T355's sampled figures (`dev/measurements/2026-11-27/lint-memory/`) bound a
pass that compiles one crate alone (0.66 GiB at the most) and one multi-crate case (`mode_a`'s eight crates, 624 MiB, three at
once), not a pass after an edit of `shared` or `core`. So it would need a cgroup-sampled measurement of wide passes at the
real `-j` beside two wide holders, for a saving bounded at 10.7 min a day (6.6 of it gone if builders keep to T583). Declined;
what would reopen it: wide lint waits in `make task-time` above about 10 min a day with builders not linting.
