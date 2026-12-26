---
kind: adopted
title: the status segment's line kept and refreshed beside the redraw
for: the status line's lane segment never drops out for a redraw - the redraw (`scripts/statusline-segment`) prints the line kept in `<git common dir>/l7r-lane/segment.txt` and starts a detached `lane segment --refresh` where it is older than FRESH, asks `l7r-gate lane segment --cached`, which waits WAIT for one only where nothing showable is kept, and never shows a line older than STALE (rust/gate/crates/lane/src/segment/kept.rs, 470 T162, S1248)
measured: 2026-12-06
measurement: ~/.cache/usage-cap-segment/failures.log, 03:49Z-04:02Z: 26 redraws past usage_cap.py's 0.5 s timeout and 1 exit 3 (a test's scratch repository), no empty run. At load 15 (23:09 local): the inline segment 92 to 429 ms over 20 runs (sorted 92 96 99 104 104 108 109 123 127 128 134 218 223 239 275 276 278 286 316 429); its child processes each 11 to 95 ms (git rev-parse, for-each-ref, rev-list, date) and a bare /bin/true 16 to 37 ms; make lane's whole status, whose hand-in reading the validation queue now takes, 0.63 s wall
command: for i in $(seq 1 20); do s=$(date +%s%N); scripts/statusline-segment >/dev/null; e=$(date +%s%N); echo $(( (e-s)/1000000 )); done | sort -n; tail ~/.cache/usage-cap-segment/failures.log
falsifier: a timeout in failures.log from the coordinator's tree once develop's good build holds 470 T162 (the redraw still past 0.5 s), or the GM reading a line as wrong that a refresh had already corrected (the one-redraw lag costing more than the dropouts it ends)
threshold: any timeout in a day of builder load; one such report from the GM (GUESS)
cost: one refresh a redraw at most (make lane's hand-in reading, about 0.6 s of CPU at load 15) in a detached process, booked nowhere; the line shown lags the lane by up to one redraw (15 s)
last-audited: never
cadence-days: 30
Three bounds of 2026-12-24, each a GUESS whose reason and what reopens it stand in COORDINATOR_KEPT_AWAKE's history (Notices that led to no act): a builder's question 15 minutes old is named, light trees none has taken for an hour are said, the GM's own hold is said once a day.
SLOW_S (30 min, a GUESS, 2026-12-24): a promotion's run is said to be slow past it. Of the runs of 54 hours under validation's hold it says 8 (31 to 119 minutes) and leaves out 40, mostly green in 8 to 20. Reopened by a stall it hid, or by lines that led to no act.
covers: SLOW_S
covers: ASKING_S
covers: LIGHT_S
covers: SAID_AGAIN_S
covers: FRESH
covers: STALE
covers: WAIT
covers: COUNT_KEPT_S
covers: LOG_END
---

The GM, 2026-12-06, `F503/rulings-2026-12-06.md`, "The status line segment that disappears for a few seconds (2026-12-06)". FRESH (10 s) sits under the status line's 15 s redraw, so each redraw asks one
refresh; STALE (120 s) is eight redraws, past one refresh under load, and the status line's own SEGMENT_KEEP (60 s) ends its
segment before then; WAIT (200 ms) leaves the 0.5 s timeout room for the script's and the binary's own starts. All three are GUESS
knobs. Weighed and not built: a resident refresher every few seconds (no lag, but make lane's reading's CPU every few seconds
under builder load whether or not a session draws).

The refresh's memory (2026-12-24): one held 380 MB and 4 to 6 s of processor time, and the redraw asked for one each 10 to 15 s. The
ranking behind the queued count held 260 MB of it, both logs parsed whole the most of the rest. The count is now shown as last made for
up to COUNT_KEPT_S (300 s) by whoever ranked last (`policy/count.rs`), the lane's text is read from its last LOG_END (4 MB, about eight
days) and further back only for the newest batch, take of main or snapshot (`segment/recent.rs`), and the rest is read from the kept
index. Both are GUESS knobs. The count can lag by five minutes: a tree handed out still reads its own ranking.

The timeouts that went on (S1248, 2026-12-26): the redraw read one file, but through a start of the gate, which it waited for, and that
start and the refresh's alone pass 0.5 s on a busy machine. The script now reads the file itself. The figures, and what is left, stand in
`docs/process/STATUS_SEGMENT_KEPT/history.md`.
