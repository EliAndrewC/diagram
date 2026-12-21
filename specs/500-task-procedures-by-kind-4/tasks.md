# Tasks - feature 500, 495's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T03 [bugfix] [kind: local/tooling] house-style delta check misreads the process claims record: save_store (claims/index.rs:311) writes docs/process/claims-blocks.json with ASCII escaping, so a decision block's curly quotation becomes \u201c escapes that exempt_spans does not take for a quotation, and the proper-name test reads the escape as the left neighbor - a British word quoted in a why.md that passes at its source fails in the record (495 T97 stop 5: HOUSE_STYLE_CORRECTED why.md:46, a curly-quoted source compiler's name); fix: write the record with ascii=false as claims-index.json is written, or exempt the generated record
      research: rendering
- [ ] T04 [kind: local/tooling] [procedure: process-decision-conversion] conversion trial 13 of at most twenty: `BUILDER_CONTEXT_CAP` (the GM, 2026-12-20: up to twenty trials, one at a time, the fixes in between; success is 2-3 clean in a row, the count of three starting with trial 12; his go before any rollout; and 2026-12-21: a trial waits only on fixes to the conversion procedure the trials before it found): its old-layout decision converted to the new format by the conversion procedure, its rule sites cited in the bare rule form; filed once trial 12's (495 T97) close-out named no procedure fix; measured as trial 12 was, with its context at the first write of CLAUDE.md and at the hand-in; successful if it leaves no obvious problem to fix and no obvious improvement to make
      research: rendering
