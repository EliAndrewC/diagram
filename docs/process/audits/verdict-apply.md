---
kind: adopted
title: a process-format fix round applied by one agent - the verdict-apply step
for: a close-out's format fix round costs one small agent's edit of the quoted passages, not a whole builder's round of rules, plan section, plan review, claims triage, checks and hand-in
measured: unmeasured
measurement: none yet - the before is five close-outs' builder fix rounds, 14-59 turns, 0.9-7.2M cache reads and 220k-1,142k weighted tokens each (485 T65's round 2: 16 min, 1,142k), 35% of the close-outs' cost (485 T132's task line, scratchpad closeout-cost.md); the after is the next close-out's apply steps, their transcripts' turns and tokens summed
first-audit: the next close-out after 485 T132 lands: each verdict-apply dispatch's turns and weighted tokens against the builder rounds' 14-59 turns and 220k-1,142k, and the next run's findings on text the step wrote
command: make rust-test CRATE=rust/gate/crates/plan_procedure ONLY="procedure::apply" (the opening check); make rust-test CRATE=rust/gate/crates/wait_reply ONLY="wait_reply::tests" (its wait form and the agent file's reply line)
falsifier: the next process-format run finding more on text the apply step wrote than a builder round's text drew (485 T24: 9 of 13 on fix-round text), or most findings set aside to a builder anyway
threshold: more than half of a run's findings set aside, or a run after an apply step finding more on the step's text than on the rest (GUESS figures); its opus at medium effort is a GUESS tier, unmeasured
cost: per fix round one agent (opus, medium) reading the verdict and the ident's directory; a set-aside finding costs one fix-reader (opus, medium) and a second apply, a builder round only where it is LEFT (490 T68)
last-audited: never
cadence-days: 14
covers: .claude/agents/verdict-apply.md
covers: .claude/agents/fix-reader.md
covers: standing orders of .claude/agents/fix-reader.md: each set-aside finding's fact read once from the code, its FIX completed with a READ: path or the finding LEFT for a builder; nothing edited or ruled; and, asked `HELD FAULTS`, each code claim of a close-out answered HELD by one open task or NOT HELD (500 T87) (490 T68; before: 490 T61's builder, 2.2M tokens, 9.7 min; trial 3's six by hand: 62 s, about 37k tokens for the apply)
covers: standing orders of .claude/agents/verdict-apply.md and docs/process/procedures/verdict-apply.md: make procedure-apply first; each quoted passage edited as its FIX says, nothing beyond the verdict; what needs a source, another decision's rule or a change outside the directory set aside, but for the one PROCESS: comment line a finding asks for in a file it names, added (495 T34; before: 495 T28's builder round, 13.64 min and 1,142,036 tokens for that line); make process-refs and the ident and text checks, the ident check asked of this ident alone (`--of`, 500 T46); a pathspec commit of the directory and that file (staged only in a held tree), filed by the close-out's one filing; a one-line reply waited on by make wait-reply FORM=verdict-apply
---

485 T132. A format fix round was a whole builder's task though the verdict already quotes each broken passage and its rule; the
GM (2026-12-16) on making it a kind: "fits into our general approach for different types of tasks getting different processes,
right?" The shape is `spec-amend`'s: a defined agent applies a reviewer's verdict, and the next review judges the edit.

Weighed and not taken: a builder briefed with a slimmer brief (the plan gates, the brief and the hand-in were the cost); the
cycle editing the directory itself (`close-out-cycle` judges nothing, and its tier and context are the dispatcher's).
