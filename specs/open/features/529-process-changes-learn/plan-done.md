# 529-process-changes-learn - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-26 -->
### T09 repair r721 (snapshot check-4025 red in rust/guard/shared/lane_facts test: one setting had no place)

- **Approach**: T09 is handed in again as it stood, on a base where the row `docs-apart-min` of `docs/settings/knobs.json` says `general`.
  **The cause**: S1539 added that setting to the list and T09 the test that every row has a place, each green in its own tree; the snapshot
  was the first tree to hold both. The test was right: it named the one row with no place, and how to mend it.
  **The fix**: the row's place, `general`, put on staging by 84c0e94ccc after the snapshot was cut, and kept here. It is `general` and not
  `never moved` because its value is a GUESS nobody has tried, so it may well move. The count in the history entry of
  `SETTING_CHANGED_WITHOUT_TASK` follows: 52 rows, 14 of them `general` (observed 2026-12-25, method: `jq` over the list).
  **Every other site**: no other row lacks a place, and no builder's tree holds a setting this list does not (observed 2026-12-25, method:
  `jq` over the list here and over the list of each tree in `.worktrees`). A setting added after this lands meets the test in its own tree.
  **Its test**: `every_setting_has_its_place_and_every_sheet_its_setting`, the red one, unchanged.

Questions taken out: Check - the repair changes no check; T09's answers stand in `tasks/closed/F529.T09.md`, handed in with it.
Questions taken out: Rule text - the repair changes no rule; T09's answers stand in `tasks/closed/F529.T09.md`, handed in with it.

