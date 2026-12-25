# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T181 the tier review of batch lane-265: finding f343 (edge, on dcffb891f0, 464 ; carried, not fixed in place, 468 T165) - The merged `dev/review-ledger.md` holds two rows for each of two passes, and `check-passes.jsonl` logs each pass only once. One is the 2026-12-06 spec-fidelity `STALE_TERMS_OK` pass (60 s, 396k in), the other the message-check `KEY 0cccc4d929b8d893` (9 s, 24k in): T78's backfill rows are lines 11175-11176 and main's landing rows are 11329-11330. The decision's "keep any row not held identically" contradicts how the ledger identifies a row: by check and cost cells (`row_key`, 461 T149). Since T80 each row answers one pass, so each spare row will silently answer a later pass with the same cost. A 9 s / 24k message-check is exactly the kind T80 was filed for, and meanwhile `make review-census` and `make reviewer-calibration` count both passes twice. Fix: drop T78's two backfill rows at 11175-11176 (main's rows already answer those passes and are on main), so each pass has one row.
      research: rendering
