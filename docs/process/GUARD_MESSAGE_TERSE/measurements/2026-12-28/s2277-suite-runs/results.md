# What a builder's run of one guard's suite was red for (S2277, 2026-12-28)

Question: of the runs of `make guard-messages SUITE=<guard>`, how many were red with no fault for the builder to mend?

**Answer.** 104 of 187 reds: 74 on a wording no review had read, 30 on another suite with no rendering at the tree's content. The other 83,
a red suite (80) or a wording failed, outgrown or typing a run time (3), stay red after S2277.

- Method: `count.py` over every session's transcript kept in the container, the calls of 2026-12-26 to 28 whose command holds `SUITE=` and
  neither `BUNDLE` nor `KEY=`, 684 results, each put in the first class its text matches.
- It does not show: a call cut short counts as a run beside the one that followed it, and a class is read from the text's words.
