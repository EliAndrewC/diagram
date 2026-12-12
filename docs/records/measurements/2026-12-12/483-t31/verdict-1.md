process-format: COORDINATOR_ONLY_ORCHESTRATES - 12 finding(s) (first run, 2026-12-12, bundle /diagram/.git/l7r-process-format/20261212T052330Z/COORDINATOR_ONLY_ORCHESTRATES.md)

terse_card: BROKEN
AT: CLAUDE.md, the whole card
WORDS: "**The rule.** In the coordinator's tree, with a builder pool standing, the main session does not build. A spec or plan amendment goes to the `spec-cycle` agent, code and every file but its own few and a small doc edit to a builder ..." (through "**Trigger.** ... as `make guard-log GUARD=coordinator` shows.")
WHY: about 3 KB, twice the standard's 1-1.5 KB. "The rule." restates the rule lines; "every file but its own few and a small doc edit to a builder" reads as if the small doc edit goes to a builder, which small_doc_edits says it does not.
FIX: cut "The rule." to its first sentence; shorten other_writes and small_doc_edits to their conditions (the filing command can go in the message).

decisions_weighed: BROKEN (1)
AT: history.md, "## The Edit tool's escape: a token in the text, or a permit opened from Bash", second Rejected bullet
WORDS: "**Rejected**: one escape, since the repairs after a carry were shell writes the permit does not cover, and 12 of the replay's 110 refusals were such repairs (10 plan.md, 2 code)."
WHY: the reason argues for one escape, not against; no Taken bullet says two escapes were chosen or why.
FIX: add "**Taken**: two escapes, ..." with the real reason (why.md's: a repair is a different act from the carry, so each escape counts its own); restate the Rejected bullet to support it.

decisions_weighed: BROKEN (2)
AT: history.md, "## Git writes: none, some, or all of them", Measurements bullet, last sentence
WORDS: "It also counted 461 T92's case, 1 review commit since 2026-11-25 changing 0 files, so T92's watch stays open in its task."
WHY: records another task's watch; weighs no decision of this ident.
FIX: cut.

decisions_weighed: BROKEN (3)
AT: history.md, "## A hand-briefed builder in the coordinator's tree", Taken bullet
WORDS: "**Taken**: the coordinator's tree's files refused to a subagent whose dispatch carried no `BUILDER-BRIEF` line, `BUILDER_BRIEF_OK` its escape."
WHY: three options weighed, the Taken names the choice without why it beat the other two.
FIX: add the reason (e.g. why judging the edit beats judging the dispatch record).

decisions_weighed: BROKEN (4)
AT: history.md, "## Every main session, or only one with a builder pool", whole entry
WORDS: "- **Weighed**: holding every main session." / "- **Rejected**: a session with no pool has nobody to hand the work to ..."
WHY: only the rejected option is stated; the choice taken appears nowhere.
FIX: add "**Taken**: only a session with a builder pool, `pool_required`."

no_always_true: BROKEN
AT: history.md, "## The first entry's Reopens: counts in calendar time, or a share of tasks", Rejected bullet
WORDS: "counts in calendar time, which rise and fall with the volume of work rather than with how often the work needs the escape."
WHY: the general case for the task_share_thresholds standard; would stand unchanged in every guarded ident.
FIX: give this ident's own reason (what the first thresholds would have read on this guard's 663 firings), or cut the clause.

behavior_named: BROKEN
AT: why.md, "**`code_writes` and `other_writes` list what the session keeps ...", last sentence
WORDS: "A git discard, which puts the committed text back, writes nothing new and is left free."
WHY: a behavior (a git form that passes) matching no rule on the card; git_writes says "every git form whose paths the command names"; under the wrong rule's paragraph.
FIX: put the exemption on the card, in git_writes or as its own rule (git_discards), cite it in the code, move the sentence to that rule's paragraph.

no_duplication: BROKEN (1)
AT: why.md, "**`code_writes` and `other_writes` list what the session keeps ..."
WORDS: "Its own files are few and stable (`tasks.md`, `request.md`, the reviewer notes and their ledgers, the review ledger, its git directory, where its make targets write)"
WHY: the card's other_writes gives this list.
FIX: keep "Its own files are few and stable"; cut the parenthesized list.

no_duplication: BROKEN (2)
AT: why.md, "**`spec_and_plan_writes` names one dispatch.**"
WORDS: "An amendment's draft, review and apply loop took six of the session's turns a review"
WHY: also in history.md 464 T84; figures are history.md's.
FIX: cut the figure; keep "the agent runs it to FAITHFUL and returns one line".

no_duplication: BROKEN (3)
AT: why.md, "**`pool_required`: a session with no builders has nobody to hand the work to.**"
WORDS: "a session with no builders has nobody to hand the work to.** The rule would only block it."
WHY: history.md's Rejected bullet says it nearly word for word.
FIX: keep the reason in why.md; shorten the history bullet to the option and a pointer to the choice.

no_duplication: BROKEN (4)
AT: why.md, "**`main_session_alone`: a subagent is who the work goes to.**", last sentence
WORDS: "`unbriefed_edits` is the one rule judging a subagent, and only its edits of the coordinator's tree."
WHY: repeats the card and the unbriefed_edits paragraph's own heading.
FIX: cut.

no_duplication: BROKEN (5)
AT: why.md, "**`log_scripts` counts commands, not intent.**", and "**`edit_permit`...**"
WORDS: "The line, `ONE_LINE_COMMANDS` (2), is a GUESS." / "a ten-minute permit (`PERMIT_SECONDS`, a GUESS)"
WHY: knob values and their GUESS status are decision figures history.md records.
FIX: cut the value and the GUESS label from why.md; the card names the knob, history.md its figure.

task_share_thresholds: BROKEN
AT: history.md, "## Scratchpad files: the Read tool refused, a Bash read free", Reopens bullet
WORDS: "**Reopens**: the escape used often for what Bash cannot show."
WHY: "used often" has no share and no window and is not marked a GUESS.
FIX: "`SCRATCH_READ_OK` used for a non-image file in over N% of the last 50 landed tasks (a GUESS)", or an event threshold with no "often".

HOLDS: particular_reasons. Checked rules not found broken: summary_first, no_title, history_bullets, runs_under_entries, why_no_ids, no_clone_words, escapes_backticked, rule_names, measured_runs.
