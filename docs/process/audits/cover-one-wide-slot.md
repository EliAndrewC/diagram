---
kind: adopted
title: the workspace coverage build takes one wide slot at -j 10
for: other trees' wide builds no longer wait out the second slot for the whole of a workspace coverage build (46-542 s each), while the build stays inside a wide holder's observed memory
measured: 2026-12-03
measurement: docs/records/measurements/2026-12-03/470-t76-one-wide-slot/results.md. A cold 29-crate build in one slot ran beside other trees' wide holders (mostly a l7r-gate tool build) for 67 of its 69 samples, p50 5.48 and max 7.70 GiB shared. After T48, samples with a workspace build alone peaked at 7.32 and samples with two other wide holders at 7.82 (2,271 samples). With no other wide holder, the build added 1.63 GiB at the median and 3.29 at most. While T48's both-slot hold stood (2026-12-02T11:00Z to 2026-12-03T00:12Z), 20 builds held both slots for 49.6 min, and other trees' slot waits inside those spans came to 177.3 of the window's 1,007.4 min.
command: python3 -I docs/records/measurements/2026-12-03/470-t76-one-wide-slot/470-t76-pairs.py <make holder-peaks AT="FROM TO" output> <its first day> 2026-12-02T11:00:52; python3 -I docs/records/measurements/2026-12-03/470-t76-one-wide-slot/470-t76-waits.py <git common dir>/l7r-events FROM [TO]; make holder-peaks FROM=<ISO>; make rust-test CRATE=rust/gate/crates/rustc (rustc::tests::cover::a_workspace_coverage_build_holds_one_wide_slot_at_its_own_jobs)
falsifier: a memguard kill, or a sample past 8.6 GiB shared, with a workspace coverage build and another wide holder live (make holder-peaks AT= over the burst)
threshold: one such kill or sample (8.6 GiB is 470 T69's line for a sample no handout should reach; 9.3 is memguard's kill). Either one sets L7R_COVER_EVERY_SLOT=1 and reopens this entry.
cost: none booked of its own. A wide build may now coincide with the workspace build, a memory risk the falsifier watches, and the handout line's 470 T69 pricing is re-read by 470 T82.
last-audited: 2026-12-03
cadence-days: 30
covers: EVERY_SLOT_DEFAULT
---
470 T48 held both wide slots because the build reached 4.85-5.23 GiB at -j 22. At T48's -j 10, T51 and T76 measured it as a wide holder like the others.

Pricing on maxima was weighed and not taken as the bar. 7.32 + 3.21 prices past the kill, but the same sum of maxima prices any two wide holders past it (11.3 GiB), and the slot design already accepts that, with an observed peak of 7.82.

Deleting `take_every` / `around_every` was declined. The knob `L7R_COVER_EVERY_SLOT=1` keeps the hold one setting away.
