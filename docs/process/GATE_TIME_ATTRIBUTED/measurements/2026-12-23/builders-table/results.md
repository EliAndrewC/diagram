# The builders' table of 2026-12-23, put together by hand, and the command that prints it now

`make builders-table` (S1274, `rust/gate/crates/measure/src/measure/builders_table.rs`) takes the place of the scripts here. They are kept as
they were run, with the paths of that day's scratch folder; the phases they read were cut from `<git common dir>/l7r-events/`.
`requests.py` grouped the compiles into requests, `m.py` modeled the crates expected, `k.py` made the table.

**The command against them, 2026-12-29** (`make builders-table SINCE=2026-12-23T19:00:00Z UNTIL=2026-12-23T22:10:00Z`): 516 T03, whose hold began
inside the scripts' window, has 6 requests and 30 runs; one request of 2 runs came after 22:10Z, so 5 and 28 stand against their 5 and 28. A
task held before 19:00Z has more than they counted (516 T19: 18 and 57 against 5 and 32), since the command reads a task whole. That
day's lines name no crates, so its crates are `-`; the lines have named them since 2026-12-25.

What follows is the report of that day as written.

## Builder compiles, 2026-12-23 19:00Z to 22:10Z

**Headline.** 556 compile minutes (summed over tasks), 548 with the builder waiting on a foreground call. 240 of them (43%) were waiting for a compiler token. I proved no compile wider than it should be. The avoidable items found are tool rebuilds (26 min) and a pre-warm that has built nothing since 14:22Z. Documentation trees compiled nothing.

## Tasks (minutes; only compiles starting from 19:00Z)

| task | state | compiles | total / p50 / max | token wait | crates got / expected | over model | new base | repeated? | tool rebuild | blocking / parallel |
|---|---|---|---|---|---|---|---|---|---|---|
| 516 T19 (1st) | released by hand | 31 | 101.6 / 2.2 / 17.8 | 57.4 | 187 / 161-177 | 5.8 | 10.3 | 3.8 | 0 | 101.4 / 0.2 |
| 511 T23 | done | 18 | 60.0 / 2.8 / 10.0 | 16.4 | 214 / 169-179 | 14.8 | 10.8 | 2.1 | 0 | 59.2 / 0.7 |
| 516 T08 | done | 10 | 57.4 / 6.1 / 13.0 | 17.3 | 217 / 220-226 | 0 | 2.0 | 0 | 6.1 | 57.1 / 0.4 |
| 516 T03 | running | 28 | 56.1 / 0.8 / 14.2 | 34.4 | 70 / 85-118 | 0 | 4.8 | 0 | 0 | 54.7 / 1.3 |
| 511 T21 | done | 8 | 47.8 / 4.5 / 18.1 | 25.0 | 80 / 62-111 | 9.8 | 14.0 | 0 | 0 | 47.4 / 0.4 |
| 511 T19 | done | 8 | 42.4 / 5.6 / 13.5 | 12.0 | 112 / 78-104 | 5.6 | 19.5 | 0.9 | 3.7 | 41.9 / 0.6 |
| 516 T01 | done | 20 | 38.5 / 1.5 / 7.9 | 15.6 | 128 / 85-122 | 0.4 | 14.1 | 1.6 | 0 | 37.2 / 1.4 |
| 502 T20 | running | 8 | 32.1 / 5.0 / 10.5 | 7.9 | 67 / 43-44 | 5.0 | 1.8 | 0 | 0 | 31.2 / 0.9 |
| 511 T93 | done | 9 | 28.8 / 3.0 / 6.2 | 12.6 | 112 / 79-121 | 3.0 | 17.2 | 0 | 0 | 28.5 / 0.3 |
| 511 T27 | done | 5 | 27.6 / 3.8 / 7.8 | 20.2 | 81 / 201 | 0 | 0 | 0 | 0 | 26.8 / 0.8 |
| 509 T48 | done | 2 | 24.2 / 17.4 / 17.4 | 12.2 | 126 / 84 | 23.1 | 0 | 0 | 0 | 24.1 / 0.2 |
| 511 T12 | done | 8 | 19.0 / 2.0 / 5.3 | 8.4 | 100 / 133 | 0 | 0 | 0 | 0 | 18.8 / 0.2 |
| 511 T76 | done | 1 | 17.0 / 17.0 / 17.0 | 0 | tool only | 0 | 0 | 0 | 17.0 | 16.7 / 0.4 |
| 516 T54 | done | 2 | 3.3 / 2.3 / 2.3 | 0.2 | 70 / 54-69 | 2.4 | 0.7 | 0 | 0 | 3.2 / 0 |

No compiles: 501 T18, 502 T29 (done); 511 T13, 511 T22, 511 T63, 519 T07 (running; 511 T22 waited 0.2 min on a shared tool build); main r698 and 511 T19 (second take, r699), both released moot; 516 T19's second take (2 min). Documentation trees (light1-4, including 503 T14, 499 T03, 502 T52, 509 T34, 509 T58): no compile, tool build or token line.

Over all compiles (158): p50 2.1 min, longest 18.1.

Columns: "expected" is workspace crates only (range: units first built in the task may or may not be stale). "Over model" means cargo compiled more than that; cargo's count includes outside crates (24 in b4's cache), so this is **not proven too wide**. "New base" is the first build of units after a take or merge. "Repeated?" is a recompile with no edit I could find; builders also edit by script, so it is unproven. Columns are parts of the total; the rest is needed work, needed tool builds, failed builds and shared-build waits.

**Tests not needed: negligible.** Unreachable crates were tested only in 516 T19 (bundle, core, uncited; 0.1 min). 502 T20 built arbiter and land_filing tests and had not run them yet (8 min of builds). Repeat test runs with no recorded edit: 516 T01 2.5 min, 511 T23 1.8, others under 1 (test seconds, summed). `test --reaching` picks the changed crates' tests that reach the change (rust/gate/crates/rustc/src/rustc/reaching.rs); `--dependents` picks the same in crates built on them (dependents.rs).

## Causes, ranked by blocking minutes (they overlap; do not add them)

1. **Waiting for a compiler token: 238 min.** 8 tokens (rust/guard/shared/base/src/mem_limit.rs:38), 2 reserved for critical and 2 for the small lane (slot/pool.rs:95,102), so long builds start on 4 ("all 4 of the 8 ... held", pool.rs:402). Examples: 511 T21 19:13Z lane build 1,086 s, 1,048 waiting; 516 T03 21:00Z dependents check of programs/land 850 s, 846 waiting. Intended (memory, priority). Near it: 497 T99, 497 T97, 511 T81.
2. **Cold units after a new base: 94 min, and nothing pre-builds them.** No `prewarm` line since 14:22:46Z (35 earlier today); logs end "stopped at its ceiling of 900 s - 79 crate(s) not built, 1 l7r-gate build not run". The pre-warm needs a free slot plus a second, and two free tokens (rustc/src/rustc/prewarm.rs:766, ceiling :118), which six builders do not leave. Examples: b9 and b4 logs; 511 T19 19:58Z, 46 crates, 809 s. Intended yield with zero effect, not a code bug as far as I read. The rebuild itself is unavoidable. No open task names it (499 T72 is a different trial).
3. **Tool builds the task's own edit calls for: 78 min.** By design (one program per area). One over-broad rule: 516 T08 `make arbiter-ask` rebuilt l7r-gate-rest (432 s) because the task edits `checks` ("no kept-build rule", scripts/gates/l7r-gate.sh:477). Also 502 T20's l7r-gate-checks, 630 s.
4. **Over the workspace model: 69 min, cause not read.** GUESS: outside crates cold for that unit kind, after lockfile moves. Examples: 509 T48 19:19Z, 38 against 15, 1,044 s; 19:42Z, 88 against 69.
5. **Dependents' compile check: 51 min of spans (28 waiting).** Already removed by 516 T19 (dbf2cac65d, 21:42Z). Examples: 509 T48 19:42Z; 516 T03 21:00Z.
6. **Tool rebuilt because no kept build held the base: 26 min (TOOL REBUILD).** 511 T76, whose change is the Makefile alone, built l7r-gate-rest for 1,021 s (20:31Z). Its HEAD was 6436d23e56, and the shared build of that staging commit had failed: E0308 in gate/crates/lane/src/segment/format.rs:86 (array declared 45, 47 entries), so "each tree there builds its own" (~/.cache/l7r-tools/build.log:12821). The broken commit came from the 511 T19 hand-in (7c54119a0b), ejected by promotion at about 20:29Z. **A real bug** (staging did not compile), since put back by hand. Others: 516 T08 l7r-rust 365 s; 511 T19 l7r-rust 112 and 108 s.
7. **Bug: a resumed builder loses the kept-build rules.** The hand-in detaches the tree (rust/gate/crates/land_hand_in/src/hand_in.rs:718) and after a conflict the builder works on detached. The narrower rules require a `task/*` branch (scripts/hooks/lib/tool-source.sh:476, :527). Verified: b2 (516 T19) detached 17:49Z to 21:41Z, its builds at 20:23Z and 20:44Z say kept_why "no task branch"; b1 (516 T08) the same at 19:36Z; b9 (502 T20, resumed held tree) is detached now. Cost: at most 6 min seen (516 T08's l7r-rust; GUESS that a kept build would have served). No open task found.
8. **Recompiles with no edit found: 8 min, unproven.** 516 T19 20:56-21:00Z rebuilt plan, task_brief, claims, land_run, task_tick one crate each; 516 T01 20:12Z land_run.

Also: 9 min waiting on another tree's shared tool build (intended, saves a rebuild); 20 min of failed compiles (ordinary errors).

## How measured, and limits

- Crates, spans and waits: the event log's `Phase` lines (`src=rust`, steps build, check, tool-build; `compiled` = crates cargo built fresh), /diagram/.git/l7r-events/. A "compile" is a tool build or a build/check line that compiled something (517 no-op lines left out).
- Expected: Cargo.toml path graph (current manifests) against edits from transcripts, the event log's `writes` and each tree's HEAD reflog. Approximate.
- Blocking: compile time inside a foreground make/wait call, a call over 30 s, or an idle gap.
- Not measured: how often a kept tool was served (asks.log has no such lines for builder trees); tool builds' crate counts (the line lists `rebuilt`, not compared); compiles before 19:00Z of tasks already under way.
- Per compile: compiles.csv (681 rows) beside this file. Its verdicts are the model's; only those described above were checked by hand.
