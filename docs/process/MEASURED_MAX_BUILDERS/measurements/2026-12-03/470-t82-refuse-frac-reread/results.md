# 470 T82: the handout line's REFUSE_FRAC 0.7 re-read after 470 T76 (measured 2026-12-03)

The question (470 T82): 470 T69 set `REFUSE_FRAC` at 0.7 and named a reopening: 470 T76 freeing the second wide slot, so that a
workspace coverage build's holders add to the same peak. T76 landed on main at 2026-12-03T00:47Z (`78fcce91ec`; `cover.rs`
`EVERY_SLOT` default 0). Does 0.7 still hold on the samples taken since?

**The answer.** Yes. 0.7 stays. Every peak in the window is lower than in T69's window, and the case T76 opened did occur.

## The window

The sampler's rows (a sample every 10 s) from 2026-12-03T00:48:10Z to 13:27:24Z: 4,365 rows, read by T69's own script unchanged.

    python3 -I dev/measurements/2026-12-02/470-t69-refuse-frac/price.py \
      /diagram/.git/l7r-events/samples/mem-samples.1.jsonl /diagram/.git/l7r-events/samples/mem-samples.jsonl \
      2026-12-03T00:48 2026-12-03T23            # -> out.txt
    make holder-peaks AT="2026-12-03T00:48 2026-12-03T23:00" > at.txt
    python3 -I dev/measurements/2026-12-03/470-t76-one-wide-slot/470-t76-pairs.py at.txt 2026-12-03 2026-12-02T10:44   # -> pairs.txt

(`at.txt`, the per-sample listing, 4,368 lines, is not kept; the command regenerates it while the samples last.)

## What the window shows

- **The case T76 opened occurred** (`pairs.txt`). A workspace build ran beside one other wide holder in 113 samples (p50 4.65,
  max 7.09 GiB shared) and beside two in 23 (max 6.34). Alone it peaked at 7.14 in 169.
- **The peaks** (`out.txt`, item 1). The highest sample was 7.39 GiB (12:34:49Z, two tool builds, 24 rustc), against T69's 7.82.
  None passed 8.6 at any count of trees held (0 to 4). `oom_kill` read 0 in every row, so no memguard kill fell.
- **The rise by band** (item 5). A band's top plus its max rise plus one tree's 0.30 stays at or under 8.18 GiB in every band
  from 3.0 to 7.5 (T69: at or under 8.61 to 7.0). Item 5's own last column prints the band's highest following peak, which here is
  the window's one peak for every band; the band sums above were computed from its rise column.
- **At 0.7** (item 3). 97.7% of samples were open to a handout (T69: 95.3%). The 180 s step-down fired on 0.0%. The worst peak
  after a possible handout was 7.69 at every f from 0.6 to 0.85 (T69: 8.12), so the window again cannot choose between them.

## Decided

`REFUSE_FRAC` stays at 0.7. Nothing in the code changes.

Declined:

- **Raising it to 0.75 now.** Every band to 7.5 now passes, but 0.7 already opens 97.7% of samples and 0.75 adds 1.1 points.
  The 7.0-7.5 band still holds only 15 samples.
- **Lowering it.** No sample came within 1.2 GiB of 8.6, and the worst peak after a handout fell.
