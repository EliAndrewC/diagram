# Tasks - feature 500, 495's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [detection] [kind: local/tooling] HOUSE_STYLE_CORRECTED: the code disagrees with the decision's text, which stands (process-drift in 495 T97's close-out): rust/gate/crates/checks/src/checks/house_style_delta.rs::already_in_base#HOUSE_STYLE_CORRECTED - git grep -q -F -- stripped base (no -x) passes a new line whose text appears only as part of a longer line anywhere in the base, and the >= 12 floor reports a short line the base did hold, where delta_fails_quick passes only a line the base held; fix: code; effect: a wrong write passes - a new line of 12+ characters with a British word that also occurs inside any longer base line (exempt rule files included) passes make quick, and a short line the base held fails it
      research: rendering
