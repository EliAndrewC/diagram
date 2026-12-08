---
kind: adopted
title: D12's likeness test - trees band and span only, load reported beside
for: a measurement window after a process change is compared with the night's reference only where its concurrency is like the night's, so a throughput or token figure is not read across two machines' worth of work
measured: 2026-11-30
measurement: 461 T243 (docs/records/measurements/2026-11-30/461-t243-like-restated/results.md): with load taken out of the test, 49 of the 8 h window starts from 2026-11-29T19:26Z to 2026-11-30T03:26Z (10-minute steps) pass, trees held 2.69-3.31, load 21.2-27.2, against the night's 3.19 (band 0.5); the first, 19:26Z-03:26Z, holds 2.69 trees, sits on the band's lower edge, and reads load 21.8 against the night's 14.1. With load tested (the old third condition, LIKE_LOAD=band), no window of the 106 from 08:46Z passes (461 T198's scan), and no restatement of the load band held (461 T242: net of the gates, the first pass moved from 19:26Z to 20:56Z to none as a 0, 120 or 600 s pad moved; slot waits 672 min in 14.8 h after the switch against 16.5 min in the night's 10 h, so the host sits at its build-slot ceiling and load measures the slots, not the work offered)
command: python3 -I docs/records/measurements/2026-11-29/461-t31-after/after-figures.py scan docs/records/measurements/2026-11-27/461-t01-night-tokens/ref-0430-1429.json <W0> (the restated test, the default LIKE_LOAD=report); LIKE_LOAD=band before it for the old test; make sampler-report SINCE= UNTIL= for the slot-wait minutes a tree-hour beside it
falsifier: a measurement over a window the restated test calls LIKE whose comparison with the night reverses (a figure better than the night's becoming worse, or the reverse) when it is read over the window's samples alone where slot waits ran near the night's rate - the restated test is blind to a saturated host by construction: the first LIKE window, 19:26Z-03:26Z, reads 5.21 slot-wait minutes a tree-hour against the night's 0.40 (13 times; make sampler-report, both windows, 2026-11-30)
threshold: one reversed comparison (reopens the test: then the slot-wait band, T242's other option, priced against the night's 0.40); LIKE_TREES_BAND 0.5 and LIKE_MIN_H 8 stay GUESS knobs
cost: none at run time; a window can now be called LIKE while its host is saturated, so every figure over one carries its load and slot waits beside it, as FR-010 asks
last-audited: 2026-11-30
cadence-days: 30
---

461 T243 (plan D12, its knob table; T198, T242). D12 called a window LIKE the night (2026-11-27 04:30Z-14:29Z: 3.19 trees held, load
14.1 on 22 cores) when it spanned 8 h or more, held trees within 0.5 of the night's, and ran median load within 0.75-1.25 times the
night's. Under the three tiers (from 2026-11-29T08:46Z) the correctness tier and the lane's gates run beside the builders, and the
sampler counts neither as a tree held, so at the night's 3 trees the load read 26.6 against 13.7 and the load band failed every
window (T198's scan). T242 tried netting the gates out and found the host at its build-slot ceiling: a slot a gate frees is taken
by a waiting builder, so gate-free load at 3 trees was 28.2 against 10.2, and the passes of the net test turned on the pad.

T242's report left a choice: drop load from the test, or test slot-wait minutes per tree-hour in its place. The record is silent
between them, so the coordinating session took the algorithmically easier route (root CLAUDE.md: "where the record is silent on a
choice, take a knob or the algorithmically easier route and say which"): load is dropped, the trees band and the span decide, and
load is printed beside every window (`LIKE_LOAD=report`, the default in `after-figures.py`). What it costs: the test no longer sees
a saturated host, so the comparison's other half - the load and slot waits of each window, read beside its figures - carries that.

Weighed and not taken: the load band restated net of the gates (461 T242: pad-dependent, above); the load band widened by the
tiers' share, gross over net (T242: the same dependence); a slot-wait-per-tree-hour band (T242's second option: a new knob with no
reference to set it from, the night's 0.40 minutes a tree-hour being near zero, so any band would be a guess about a figure the
night barely had; it is what the threshold above reopens).
