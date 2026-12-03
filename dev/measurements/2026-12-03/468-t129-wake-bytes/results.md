# 468 T129: wakes and bytes before and after (review f196)

Load this file when: weighing what 468 T129's informational `owed` lines saved.

`python3 -I replay.py <common>/l7r-lane/lane.jsonl <from> <to>` replays the `owed` lines the session is shown (a line moved
to the runner's agent or written `shown` excluded, as `lane_wake::owed` excludes them). BEFORE: each line is a wake (lines
written in the same second count as one) and is printed whole. AFTER: a line that is `info` (a batch landed in the landed
line's own form, a filings fast-forward, a heartbeat while one of `wake.rs`'s `MOVES` events of the landing runner lies within
`LANE_STALL_S`) wakes nothing and rides, less its `lane: `, in one `lane: meanwhile, owing nothing: ...` line ahead of the next
owing line. Bytes: each printed line plus its newline. Read 2026-12-03 ~12:20Z over `/diagram/.git/l7r-lane/lane.jsonl`.

| window (UTC) | owed lines shown | wakes before -> after | bytes in wakes before -> after | info lines after the window's last wake |
|---|---|---|---|---|
| 2026-12-03 11:09-11:23 | 4 | 4 -> 0 | 343 -> 0 | 4 (323 bytes) |
| 2026-12-03 08:30-11:30 | 13 | 10 -> 3 | 3,190 -> 2,606 | 5 (611 bytes) |
| 2026-12-03, the day so far | 61 | 55 -> 36 | 27,070 -> 26,480 | 7 (831 bytes) |
| 2026-12-01, the whole day | 199 | 194 -> 170 | 124,476 -> 124,992 | 0 |

READING: the change saves WAKES (turns), not bytes. Every info line is still shown once: in the next wake's summary line, or
whole at a prompt if the prompt hook takes it first (the mark moves once, so never both). Over 08:30-11:30Z, 2,606 + 611 =
3,217 bytes after against 3,190 before: +27 bytes, the summary's header less the dropped `lane: ` prefixes. On 2026-12-01 the
summary headers outweigh the prefixes (+516 bytes). Not measured: the context each saved wake would have re-read.

The commit (ced83a9239) read the day as 54 -> 36 earlier the same day, over a shorter log.
