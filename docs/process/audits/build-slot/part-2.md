# build-slot - part 2 of 2

Part 2 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The hold's start mark (470 T49)

Each slot taken writes one line to `holds.jsonl` beside the slot files at its take (`rust/gate/crates/rustc/src/rustc/slot/mark.rs`,
`scripts/hooks/lib/build-slot.sh`), so a holder the memguard kills, which writes no `Phase` line, is still there to join: at the
2026-12-02 01:40:20Z kill, 12 to 19 rustc and 7.33-8.00 GiB had only a one-crate lint recorded
(`docs/records/measurements/2026-12-02/470-t45-holder-peaks/results.md`). `ROTATE_BYTES` (GUESS, 4 MiB): about 20,000 marks of about 200 bytes,
five days at 2026-12-01's 4,000 holds, moved aside once to `holds.1.jsonl`; it costs disk, not time - one append a hold. What would
move it: a census wanting a longer window than the two files hold.

`make holder-peaks` (470 T50, `rust/gate/crates/measure/src/measure/holders/report.rs`) is T45's `holders.py` made a measure
subcommand, the census that reads each holder kind's memory against this entry's slots. Its `SHORTEST_S` (20 s: a holder shorter is
left out, two samples at the most at the sampler's 10 s) and `BASE_S` (30 s: a holder's base is the lowest sample in that many seconds
before it starts) are the script's own cut-offs, GUESS knobs of a measurement, not of the slots: they cost nothing at run time. What
would move them: a sampler interval other than 10 s.


## The token pool (477 T700)

Adopted 2026-12-17, superseding the slot's -j above (the GM, 2026-12-17: "Why do we have a limit on the number of compilers per
builder when the thing that we're trying to throttle is the total number of simultaneously running compilers?"): every cargo a
slot's take starts joins ONE machine-wide pool of `L7R_BUILD_TOKENS` compiler tokens (8, UNRESEARCHED), files `token-<i>` beside
the slot files, each an `flock(2)` freed by its holder's death (`rustc/slot/pool.rs`). The cargo joins through a GNU make jobserver
fifo of its own (`CARGO_MAKEFLAGS`, `--jobserver-auth=fifo:<path>`; cargo 1.87 verified on a scratch build of `l7r_gate_core`:
0 tokens ran one rustc at once, 5 m 07 s; 2 tokens 2 m 10 s), fed a token at a time by a broker thread while cargo reads and
emptied of every byte returned or left unread. A lone build so takes all 8, where the fixed -j gave it 3; the rustc at once are
the pool's count however many slots are held. Tokens 0-1 (`L7R_BUILD_TOKENS_RESERVED`, 2) only a run marked
`L7R_BUILD_CRITICAL` takes - the correctness tier's makes and, since this, the lane gate's. A call waiting for its first token
holds `token-want`, and no broker takes a further token meanwhile. The slots stay, bounding the compiling cargo calls; the
shell's tool builds (`build-slot.sh`) keep their fixed -j for now. Falsifier: a memguard kill or a shared sample past 9.0 GiB
with no more than 8 rustc live, or the tier's compile minutes a code-changing snapshot no lower than 477 T694's before
(check-2951..2985, 192.1 compile minutes over 19 snapshots); either sends `L7R_BUILD_TOKENS` down or the pool back
(`L7R_BUILD_TOKENS=0`, cargo's own -j).
