# 451 T373 - which guard makes a hook on an Edit take ten times a hook on a Bash call

Measured 2026-11-26, 18:26 to 19:25 local, by a measurement builder. No source file changed. Every figure is wall milliseconds of
one hook call unless it says otherwise, written median / 90th centile over 20 counted runs after one warm-up round, the arms of a
run interleaved round-robin (`t373-time.py`). The machine was shared with other builders the whole time: load1 ran from 4.4 to 53
(22 cores), each table row carries its own range, and a row taken above load 20 is marked LOADED where it is used.

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](t373-results/part-1.md): The answer in four lines; How it was measured, and what it could not touch; (1) Which guard; (2) The day's cost - an ESTIMATE
- [part-2.md](t373-results/part-2.md): (3) The levers, each priced against (1). None built.; Files; Not measured
