---
kind: adopted
title: the task time tie's spells (SPELL_S)
for: make tier-counts and make task-time tie each Phase line to its run in seconds, not minutes, over a week's window, the same run chosen
measured: 2026-12-09
measurement: make tier-counts over 2026-12-02T12:00Z to 12-09T12:00Z, 13m21s wall and 584 s user before (load 21 to 31 on 22 cores), 1m05s and 37 s after (load 30 to 57), the two reports identical by diff; the tie alone 509 s of 692 s before, about 14 s after (temporary phase timers, removed) - one session held 22,937 of a 72-hour read's 28,058 runs and its 107,358 lines each weighed every one (477 T297)
command: /usr/bin/time -v make tier-counts SINCE=2026-12-02T12:00:00Z UNTIL=2026-12-09T12:00:00Z
falsifier: a window whose runs are mostly longer than a spell, so each is filed under many spells and the filing costs more than the weighing it saves; or a report that differs from the unspelled tie's
threshold: the tie's share of a week's make tier-counts back above 1 minute, or any figure of the report changed (GUESS)
cost: none of its own: it is inside make tier-counts' and make task-time's own runs
last-audited: 2026-12-09
cadence-days: 90
covers: SPELL_S
---

477 T297. `where_time::columns::ran::tie` weighed each `Phase` line against every run of its session, and every pool builder
shares its session's id, so the work grew as the square of the window. Each run is now filed under every 900-second spell its span
meets, and a line weighs only its own spell's runs, in the runs' order. A run that holds a line holds its start, so the same run is
chosen. The width moves only the work: of 28,058 runs, 123 ran longer than a spell (2026-12-09). No other width was measured: a
GUESS work knob.
