# 468 T231: validation's wide lint against the small lane, the static group's wall

Measured 2026-12-06 by T231's builder in pool tree b2 (`b01ddeb45a`), and from the lane's own Phase lines. The question (the task
line): 468 T225's wide lint (`rust/gate/crates/rustc/src/rustc/lint/wide.rs`, `L7R_LINT_WIDE` default 3) showed no saving in one
warm run a side; measure it against the lane under matched load, several runs, by the static group's wall, and keep the width or
set it 0.

**Answer: set it 0.** The width cannot shorten the static group's wall while `rust cover` runs, and it is no faster at the lint
itself; it costs 2.8 times the CPU and holds a wide build slot for the lint's whole length.

## 1. The lane's own validations (the static group's wall)

Source: every `Phase` line of `/diagram/.git/l7r-events/*.jsonl` with `clone` `/diagram/.worktrees/land`, a `gate` `static` line
(the group) with the `static` step lines (`rust lint --own origin/main`, `rust cover`) and the per-crate `rust` `lint` lines
inside it; from 2026-12-05T20:16Z (the first run with `LINT_OWN`) to 2026-12-06T02:35Z. The lane runs wide from 22:50Z: its
`lint-wide-<i>` places under `/diagram/.cargo-cache/land/` were made 22:50:57-22:52:23Z, and from that run on the per-crate lint
lines overlap (sum of their spans over the lint's wall 3.24-4.14 on 6-7 crates, 1.54 on 2, against 0.99-1.00 before). Table: `lane-static.tsv`.

| | runs | static wall s | lint wall s | cover wall s | static wall set by |
|---|---|---|---|---|---|
| lane (one pass at a time) | 8 | 36-406 | 26-224 | 1-404 | cover 7, lint 1 (20:35Z: cover 1 s, one crate, lint 35 s) |
| wide (3) | 7 | 232-661 | 61-223 | 231-660 | cover 7 |

In 14 of the 15 the group's wall is `rust cover`'s within 4 s; in every wide run the lint ended 109-449 s before the cover did.
So the lint's width moves the static group's wall only when the cover has nothing to do, once in 15 here, and then with one crate.

The one way the width reaches the wall is through the cover, the critical path, and the cover build's start after the group's
start reads that way: lane runs 2, 116, 36, 9, 18, 7, 12 s (median 12); wide runs 38, 37, 4, 26, 27, 32, 94 s (median 32). The
loads were alike (1-minute load mean over the lint's span: lane 15.6-53.8, median 30.3; wide 18.6-40.9, median 37.1). Not
attributed: the slot holds log (`~/.cache/l7r-build-slots/holds.jsonl`) has no end times, so the cover's wait cannot be laid on
the lint's wide slot by the record; it is a reading, not a proof.

Units compiled per lint (the `compiled` fields summed): wide 26-93 on 2-7 crates, lane 0-33 - each wide place re-checks a changed
dependency (`rust/gate`'s 30-58 a run).

## 2. Interleaved in a pool tree, matched load (the lint's own wall)

Method: `scripts/gates/l7r-gate.sh rust lint --own origin/main --wide` (the lane's command) in b2, `L7R_RUST_FRESH=1` (no kept
green result stands) and `L7R_LINT_WIDE=3` (W) or `0` (L), in the order W L L W L W W L so drift falls on both arms. Before each
run the `src/*.rs` files of rust/gate, gate/crates/{lane,rustc,task,land,measure}, guard and guard/shared were touched (mtime only,
no content change), so every pass re-checks as after a batch's change. The owed crates were 4: rust/gate, gate/crates/lane,
gate/crates/task, guard/shared. Wall by `date +%s.%N` around the call, CPU by `/usr/bin/time -f '%U %S'` (the process and its
waited children), load by `/proc/loadavg` every 5 s. One warm-up a side first, not counted (W 156.4 s with stale places; L 160.5 s,
its first a kept-result no-op of 1.5 s until `L7R_RUST_FRESH` was set). Rows: `ab.tsv`; each pass's and slot's Phase line:
`ab-passes.txt`.

| arm | wall s (4 runs) | mean | load1 mean | CPU user+sys s, mean | units compiled | wide-slot wait s |
|---|---|---|---|---|---|---|
| wide (3) | 102.9, 114.5, 200.3, 198.5 | 154.1 | 27.7, 20.8, 43.2, 39.8 | 169.0 | 84 (48+21+13+2; 83 once) | 0, 38, 109, 11 |
| lane (0) | 83.3, 78.5, 143.0, 172.5 | 119.3 | 22.1, 21.6, 21.3, 46.2 | 60.0 | 33 (30+1+1+1) | none (one overflow onto a wide slot, 39 s) |

Matched by load: at 20-28 wide 102.9 and 114.5 s against the lane's 83.3, 78.5 and 143.0; at 40-46 wide 200.3 and 198.5 against
172.5. Taking the wide slot's wait out, wide is still 76-188 s. Inside a wide run the longest crate (guard/shared, 47-130 s a pass,
starting 8-55 s in) sets its end, and the side-by-side passes each run longer than alone (`lane` 17-41 s alone, 32-115 s wide).

## 3. Levers priced

- **Width 0** (filed T256): the lint back in the small lane. Saves no static wall where cover runs (14 of 15) and gives up at most
  one pass's overlap where it does not; frees one of the 4 wide slots for the lint's 61-223 s a validation, about 110 CPU-s a run
  (169.0 against 60.0), and, if the cover's later start is the lint's slot, a median 20 s on the group's wall (12 against 32 s) -
  about 17 min/day at the 51 `make done` validations the land tree ran on 2026-12-05 (66 with `make land`'s). Chosen.
- **A width above 3 or a shared place**: declined unpriced - more places re-check the changed dependency more often, and one place
  serializes on cargo's directory lock (wide.rs's own note); neither can beat a lint that is already off the critical path.
- **Lint first in the group's order, or cover first**: not a lever - `make static` runs every step side by side
  (`scripts/gates/static-run.sh`).
