When the thing being fixed is what slows everything down, each hour the fix waits is lost to all the other work as well. Skipping the
queue alone does not end the wait, since the full gate still stands before `main`.

- **`named_expedite`: the route takes a check off `main`**, so it is the GM's to open, each time.
- **`broken_gate_gone_round`: a fault in a gate never mends itself from behind that gate.** Each run meets the same red or the same stall, and
  the line behind it grows, so a fix filed into that line has not been acted on. An expedite asks whether a change may skip the wait; here
  the wait has no end, and to ask first only lengthens it.
- **`own_tests_first`: the change's own tests are the quick part of the gate** and the part likeliest to catch its own fault. What is
  put off is the rest of the workspace.
- **`gate_excused`: those two conditions are the full gate seen from the push.** The others ask different things: whether the feature is
  done, and whether the merge can be made at all.
  - The stamp check in the sync script is a separate one with an escape of its own, `GATE_STAMP_OK`; an expedite needs both.
- **`develop_for_chance_red`: each batch that goes red by chance costs a run and a search, and the fix waits behind them.** So the
  route is open only to what mends such a red. `main` is not reached by it, so the GM's word is not asked each time.
- **`develop_tests_first`: only the wait is skipped.** Promotion asks no more of a change than these checks. The named tests are run
  afresh because a kept green says nothing of a test that fails by chance.
- **`gate_owed_after`: the gate is put off, not dropped.** Nothing records that it is owed but the line the push prints, so a session
  that does not read it leaves `main` unchecked: a gap.
