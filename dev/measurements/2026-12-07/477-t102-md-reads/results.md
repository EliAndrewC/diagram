# 477 T102: the .md files read most, by whom, at what token cost (2026-11-30 to 2026-12-07)

The ask (the GM, 2026-12-07): "make sure we're not blowing through our token budget by reading and processing any especially large
files over and over again ... same with any other .md file we need to read a lot". 481 (FR-014, FR-015) owns `docs/guards.md` and
the guard work's own reads; this record measures every other file and files a split task for each over the threshold.

## Commands

Run from `/diagram/.worktrees/b2` at 2026-12-07 ~15:45Z (the window ends 15:00Z):

- `python3 dev/measurements/2026-12-07/477-t102-md-reads/md_reads.py 2026-11-30T00:00:00Z 2026-12-07T15:00:00Z > md_reads.txt`
  (78 s wall, peak RSS 100,628 KB, measured by `/usr/bin/time -v`). 477 T113 replaced the script with
  `make reads RANK=1 SINCE=2026-11-30T00:00:00Z UNTIL=2026-12-07T15:00:00Z` (`l7r-gate measure reads --rank`, `reads/rank.rs`) and
  deleted it; that run, 2026-12-07 from `/diagram/.worktrees/b3`, streamed: 62 s wall, peak RSS 30,368 KB, the same 21,253
  events over 2,418 files, 35.76M entry tokens (line-matched by `measure reads`' run rule, which counts a short line inside a
  matched run; `docs/guards.md`, split by 481 T01 since, counted whole there)
- `python3 dev/measurements/2026-12-07/477-t102-md-reads/gate_split.py 2026-11-30T00:00:00Z 2026-12-07T15:00:00Z > gate_split.txt`
  (streamed line by line, peak RSS about 26 MB). Its first version read each transcript whole and reached 6.8 GB; the kernel
  killed it at the containers' shared 10 GB cap (10:40 local), and its output was discarded.

Each script's docstring holds its method. In short:

- **Sources:** the 2,792 `-diagram*` transcripts (sessions and subagents) with records in the window.
- **What counts as a read:**
  - a Read of a `.md` path;
  - a Grep naming one;
  - a Bash naming one and running cat, head, tail, sed, awk, grep, rg, wc or nl;
  - `make plan-section`, counted to `<plan.md via plan-section>`;
  - a `nested_memory` attachment, the folder `CLAUDE.md` attached when a file under it is read.
- **Entry tokens:** a Read's or attachment's bytes / 4. A Bash or Grep result counts only its lines of 20 characters or more
  found in the file as it is now (a lower bound). `whole-output tokens` is the upper bound.
- **Carried token-calls:** entry tokens times the transcript's later model calls, each a cache read at about 0.1 the input
  price. This is an upper bound, since a compaction drops them.
- **Agent type:** from the subagent's `.meta.json`. A transcript whose first prompt has `BUILDER-BRIEF` is a builder:
  - `builder`: the defined agent, since 470 T103;
  - `builder(general-purpose)`: before 470 T103;
  - `builder(headless)`: a lane launch.

## Figures (units: bytes, tokens at 4 bytes a token)

All `.md` reads: 21,253 events over 2,418 files, 35.43M entry tokens, 1,200M carried token-calls.

| rank | file | size now | reads | transcripts | entry tokens | carried token-calls | by whom |
|---|---|---|---|---|---|---|---|
| 1 | `rust/gate/CLAUDE.md` | 115,765 | 955 | 683 | 14,244,489 (40% of all) | 382M | builders 927 (attached 654 times) |
| 2 | `scripts/container/builder/common.md` | 19,510 | 877 | - | 3,362,903 | 128M | builders (their `Read first`) |
| 3 | `rust/guard/CLAUDE.md` | 32,840 | 535 | 443 | 2,704,168 | 174M | builders 517 (attached 434 times) |
| 4 | `<plan.md via plan-section>` | - | 1,528 | 958 | 2,274,701 | 89M | builders |
| 5 | `scripts/container/builder-report-format.md` | 5,368 | about 1,530 | - | about 1.68M | 13M | builders, once each |
| 6 | `l7r/diagram/CLAUDE.md` | 17,393 | 140 | - | 513,500 | 13M | - |
| 7 | `scripts/container/builder-brief.md` | 17,980 | 506 | 360 | 400,997 | 18M | builder(general-purpose) 480, all before 2026-12-03 |
| - | `docs/process-decisions.md` | 156,251 | 441 | 153 | 118,351 (whole-output 242,235) | 17M | mostly greps; largest one read 14,469 bytes |
| - | `docs/guards.md` (481's) | 202,276 | 206 | 79 | 58,923 (whole-output 146,496) | 1.9M | mostly greps |

Rows 5 and 6 are from the first run's TOP-25 list (window to 2026-12-08); every other row is from `md_reads.txt`.

The classes:

| class | files | reads | entry tokens |
|---|---|---|---|
| lane tier-review bundles `.git/l7r-lane/reviews/*.md` (270-420 KB each, read by `spec-fidelity`) | 419 | 1,066 | 4.17M (8.9k a reviewing transcript) |
| check bundles `/tmp/l7r-check/*/MANIFEST.md` | 232 | 485 | 1.90M |
| `specs/*/plan.md` read directly | 44 | 988 | 0.45M |
| all folder `CLAUDE.md` files | 43 | 2,380 | 17.88M |

By agent type:

| agent type | entry tokens |
|---|---|
| `builder(general-purpose)` | 12.03M |
| `builder` | 11.90M |
| `spec-fidelity` | 4.73M |
| `builder(headless)` | 3.06M |
| `spec-amend` | 0.91M |
| the coordinating sessions | 0.38M |

`rust/gate/CLAUDE.md` by day (reads/entry tokens): 11-30 78/1,156k; 12-01 99/1,402k; 12-02 145/1,986k; 12-03 69/1,084k; 12-04
39/553k; 12-05 156/2,709k; 12-06 173/2,828k; 12-07 202/2,672k. The file was 62,264 bytes on 2026-11-28 (a718a4474b) and is
115,765 now (4ad7e81852). It has one heading and a 28-crate module table; its longest line is 5,207 bytes.

The split of `rust/gate/CLAUDE.md` (`gate_split.txt`):

- **Its parts:** index text 11,651 bytes; crate rows 104,114. The largest crates are `lane` 21,206, `rustc` 12,892, `land`
  12,799, `task` 9,638 and `measure` 7,873.
- **The crates touched:** of the 654 transcripts that got it attached, 500 touched one crate under `rust/gate/crates/` by Read,
  Edit or Write, 80 touched 2, 15 touched 3 or more, and 59 touched none.
- **The price:** at today's size, the attachments cost 18.93M tokens. An index plus the crates touched would cost 4.11M, 78.3%
  less, about 14.8M tokens a week.

## The threshold and what is filed

The threshold: a file over 20,000 bytes (FR-014's bar) read for 1M entry tokens or more in the window. It is a GUESS, a knob.

**Filed:**

- `rust/gate/CLAUDE.md`, split per crate: **477 T110**.
- `rust/guard/CLAUDE.md`, split into an index plus `src/guards/` (rows 17,169) and `shared/` (rows 12,283): **477 T111**.
  - The estimate is 40-55% saved, about 1.1-1.5M tokens a week.
  - It waits on 481 FR-009, which moves "Writing a guard" into this file.
- `scripts/container/builder/common.md`, trimmed or split by kind: **477 T112**.
  - It is under the size bar but second in cost.
  - Each 1,000 bytes cut saves about 219k entry tokens a week.

**Not filed:**

- `<plan.md via plan-section>`: this is already the narrow route, 1.5k tokens a call.
- `builder-brief.md`: its reads ended with 472 T22, and only 7 have been made since 2026-12-03.
- The lane tier-review bundles and the check bundles: each is generated and read once by its reviewer, not read over and over.
- `docs/process-decisions.md`, the specs' plans and specs: these are mostly greps, each file far under 1M tokens.
- `docs/guards.md`: 481 owns it (FR-014). It cost 58,923 line-matched tokens over the window, rank 30, mostly greps.
