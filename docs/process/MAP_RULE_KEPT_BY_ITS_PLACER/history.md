## The engine's guide to where a rule goes (2026-12-26, 503 T66)

- **Weighed**: the guide's page on the gate, kept beside this decision, against its rules joined here.
- **Taken**: joined, as `built_once`, `defect_tests_its_placer`, `record_searched_first` and `hand_drawn_checked`. The GM's words behind
  them: `specs/141-checks-and-corpus-audit/`, `specs/166-retire-the-check-battery/gm-request.md` and
  `specs/287-placer-guarantees/request.md`.
  Feature 166 retired the 142 checks of finished maps, a row for each in
  `specs/166-retire-the-check-battery/migration-record.md`; feature 287 retired 84 tests more, with what each is guaranteed by in
  its `research.md`, R8. A test of a finished map was kept only where no one placer owns the thing.
- **Reopens**: a defect that no placer's test could have shown.

## Place then check, or place right (2026-10-24, 2026-10-25, 417)

- **Weighed**: the finished map audited and mended, as the Python engine did, against each rule asked by its placer.
- **Taken**: all of the rules. The GM ruled out placing and then checking on 2026-10-24, in 417 request.md, and approved the
  wording the next day: `specs/503-top-level-tidy/rulings-2026-10-25.md`.
- **Rejected**: a guard that finds repairs in the code: it would refuse correct work.
- **Reopens**: a rule that cannot be asked of one candidate alone.
- **Measurements**: the first count
  - `2026-12-23T18-22-17Z`: 21 lines use such words, tests left out; they were counted and not opened
