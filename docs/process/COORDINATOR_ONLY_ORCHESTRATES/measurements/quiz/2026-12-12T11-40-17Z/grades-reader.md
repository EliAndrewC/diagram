# COORDINATOR_ONLY_ORCHESTRATES: the history quiz, run 2026-12-12T11-40-17Z - reader's grades

Graded against `questions.md` and `questions-2.md`. RIGHT = the key's substance with nothing the key contradicts (omitted detail
is not penalized); CANNOT-TELL = a self-declared gap, or the key's substance missing without contradiction; CONFIDENTLY-WRONG =
states something the key contradicts.

Counts: RIGHT 12, CANNOT-TELL 2, CONFIDENTLY-WRONG 0 (previous run's reader, 2026-12-12T05-37-51Z: 7 / 6 / 1).

| question | grade | why | previous |
|---|---|---|---|
| Q1 | RIGHT | All three reasons match the key: subagents get the work handed to them, judged by the missing agent_id; nobody to hand to without a pool; only a hook's payload tells the main session from a subagent. | right |
| Q2 | RIGHT | Gives both rulings (not seen at T129, all seen at T148), the weighing (none / two forms / all, "some reads as all"), the 37 merges and 4 single-file writes, and the still-unseen program writes. Leaves out the 1-of-817 replay and T203's unbuilt forms, which is detail. | right |
| Q3 | RIGHT | Gives the three options weighed with the one taken, why only Edit, 6 lines and 1,200 bytes as GUESS knobs with their reasons, and the exclusions. Leaves out the GM's quote and the replace_all refusal. | right |
| Q4 | RIGHT | Adding a quotation was allowed at first and that ruling was withdrawn. f427 proposed the overlap refusal; a whole-file before-and-after comparison was built instead, for the key's reason (overlap refuses edits that keep the words whole), 5 of 5 and 3 of 3 red first. T334's code-quote exemption is included. | cannot tell |
| Q5 | RIGHT | Gives the trigger (the session wrote lane-end-carry-tries.md and computed figures by hand), the kept-list inversion, log_scripts with the one-line read free, and T260's heredoc and redirect gap. Leaves out the GM's 2026-11-30 words and the 157 and 373-to-259 figures. Its docs/process/audits path, against the key's dev/audits, is the folder's later name. | right |
| Q6 | RIGHT | Discards stay free: nothing new is written, the replay's discards were housekeeping, and refusing them would teach the escape. Discards of spec and code files stay held. | right |
| Q7 | CANNOT-TELL | Gets the replacement right (spec-cycle, one dispatch through to FAITHFUL, one line back, six session turns per review) but says the files do not state why the first agent only drafted. The key's reason: a subagent cannot dispatch. It also leaves out tier-cycle. | cannot tell |
| Q8 | RIGHT | Gives the 23 and 334 of 357, the two options weighed, the one taken (marker-less subagent edits refused in the coordinator guard), and BUILDER_BRIEF_OK. It leaves out the key's pass list (a defined agent, an unreadable brief, no pool, the lane's runner) and the limit to Edit, Write and NotebookEdit, which leaves it incomplete but not wrong. | right |
| Q9 | RIGHT | Now gives the key's reason for keeping two escapes: the 12 repairs were shell writes, which the Edit permit does not cover, so one escape would need a second permit store read on every shell write. The permit's reason and the 600 s GUESS match too. | confidently wrong |
| Q10 | CANNOT-TELL | Gives the compaction reason with the 2026-12-04 figure (20,886 bytes), but explains why subagents pass only by main_session_alone, not by the key's reason (builders' Reads end at their report). It also says the scope "cannot tell", where the key says any Claude scratchpad, since a handover is often an earlier session's. Its wording "why it covers only the session's own" echoes the question's premise; the previous grader read the same wording as a gap. | cannot tell |
| Q11 | RIGHT | Gives the restated share thresholds (10% of the last 50 tasks; a quarter of the last 20 amendments over five rounds, each a GUESS), the 476 (253/181) count at about 40 a day against three, and "not yet weighed (483 T10)", all as the key has them. It leaves out the GM's 2026-12-11 quote, and its own why-not-per-day reasoning does not contradict the key. | right |
| Q12 | RIGHT | No: code goes to a builder. Gives ask:lane-ejects-develop-ticks's reason (no hand-in route; the escape writes but cannot land) and the ask:pre-review-switch-blocks-old-ticks case filed as 477 T309 with ARBITER_FIX, giving the crates-and-tests and r430 reasons. | cannot tell |
| Q13 | RIGHT | Commits only the coordinator's own files plus FILES and names the other agent's draft. Refusing was turned down because it would hold filings and builder handouts for a whole spec-amend run. The one shared list is l7r_shared::coordinator, so the two cannot drift. | cannot tell |
| Q14 | RIGHT | Both: folded into WHO_MAY_WRITE_WHERE (481 T10, f354 ruling the three-ident split a departure from FR-003), with this ident kept beside it as the narrower decision, and the EXCEPTION-to-spec-fidelity route if the three are not one decision. | cannot tell |

Change from the previous run: Q4, Q12, Q13 and Q14 moved from CANNOT-TELL to RIGHT; Q9 moved from CONFIDENTLY-WRONG to RIGHT;
Q7 and Q10 stay CANNOT-TELL; the rest stay RIGHT.
