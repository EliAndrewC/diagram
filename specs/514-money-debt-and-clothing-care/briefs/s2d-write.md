<!-- page-load: kind=assertions -->
# Brief - feature 514, when Japan's rulers cancelled debts (diagram#50 Q3). Session S2d: write, a third continuation

You are a FRESH session for the record edits of one queue. Work in this tree (`/diagram/.worktrees/pages5`). The research record's `CLAUDE.md` applies to you above all, along with `research/money-requests.md`.

**FIRST, read `specs/514-money-debt-and-clothing-care/briefs/shared.md` whole**: the machine, the other queues, the rules of a figure and the procedure (its section 3) bind you and are not repeated here. Then `request.md` beside its folder, section "diagram#50, verbatim", its part 3. Your queue's letter is `b`; the handoffs so far are `specs/514-money-debt-and-clothing-care/briefs/qb-handoff.md` and `qb-handoff-2.md` (read Session S2c's section), and you append your own `## Session S2d` section to `qb-handoff-2.md`.

**What is asked** (part 3): "What did the shogunate's and domains' debt cancellations and moratoria do (the *kien rei* of 1789 and 1843 wiping out samurai debts to the rice brokers; medieval *tokusei* edicts), and how did lenders answer them?" Figure: "the cancellations with their dates, scope and sums."

**What stands.** `0480` (default, Japan) is 34 bytes under its 20,000 cap, so the move below comes before any addition to it. Its two sections `default-japan-cancel` and `default-japan-tokusei` hold the cancellations of 1789, 1843 and 1840 (Mito) and the edicts of 1441 to 1520. It has nothing on what the rice brokers lost in 1789 or what was done to their loans in the 12th month of Tenpo 14 (early 1844). The rice brokers themselves are 0142, a standing page: named by file, never edited.

**Before your first edit of 0480**, see that its earlier checks are answered: the hook refuses an edit while a returned check is not (`make record-checked CHECK=source-reader BUNDLE=<its bundle> RESULT="..."`, no timeout on it: 1 to 3 minutes each). A `KEY=` bundle carries that source's notes on every page: a cap met on 0479 was ruled `accept` for S2c, whose handoff has the ruling.

**How the scans are read.** Machine text of a National Diet Library book: `https://lab.ndl.go.jp/dl/api/book/fulltext-json/<pid>` (its `list`, an entry a page, `page` and `contents`). Page image: `https://dl.ndl.go.jp/api/iiif/<pid>/R<frame, 7 digits>/full/2400,/0/default.jpg`. A footnote links `https://dl.ndl.go.jp/pid/<pid>/1/<frame>`, archived first (`make archive`, one background run for all).

**Leads, none cited yet.** The brokers' own papers, 『札差』, two volumes in manuscript (pids 2548653 and 2548654). The writing is cursive and the machine reading errs: a passage is cited only where it was read on the image.
- 2548654, frame 9 (and 14, the same order again), 8th month of Tenpo 13 (1842), read on its image by S2c: a cancellation of the brokers' loans "might have been ordered", but some brokers would hardly have kept going, and they had lowered their interest, so there is none; a low-interest loan at the Saruyacho office is opened, those deep in debt are to pay off the brokers with it, and in the 25th year the rest is cancelled; the brokers are to put old debts on long installments without interest.
- 2548654, frames 15 to 23 and 32 (machine text): the brokers' offers in answer: debts of ten years and older without interest, at 5 bales a year for each 100 bales of stipend, or 2 ryo; where more than one former broker is owed, half of what was paid until then.
- 2548653, frame 35 (machine text): in the 12th month of the year of the hare (Tenpo 14, so January or February 1844) all their loans to retainers, new and old alike, were put on yearly installments, those already on installments at 1 ryo 2 bu a year for each 100 bales whatever the sum. Whether interest was struck off is to be read there. Frames 17, 20, 22 and 40: brokers then asked to repay the government's own loans to them over 20 years without interest.
- `koda-1928-nihon-keizaishi-kenkyu`, only if `pages10` has landed in your tree: 1,187,808 ryo of 1789, the 20,000 ryo lent them, their stop on lending, the terms of early 1844 (frames 41-51, 63-64).
- 維新史 1 (`ishinshi-1-ndl`, pid 1262064), frame 204, machine text only: 93 brokers and 120,000 ryo lent them, against Koda's 20,000: name both, or neither if Koda has not landed.

Cautions: refusal of suits, installments and cancellation are three things. A 12th month falls early in the next Western year; give both. The brokers' papers are their own side of it.

## Your items

1. Reserve a NEW question, its title asking when Japan's rulers cancelled debts, `subject=money` first, and MOVE 0480's sections `default-japan-cancel` and `default-japan-tokusei` into it whole with their notes and originals, leaving in 0480 the pointing sentence of the record's split rule. 0480's opening sentences on 1789 and the 1400s keep their notes there. Mend the links of 0479 and 0481 that point to a moved section, if any.
2. Read the leads above on their images and write what they hold into the new question: what the rice brokers' loans were put to in 1842 and early 1844, and how the brokers answered, each with its verdict.

Implementation-check terms: `bankrupt|cancel.*debt|default on`.

Then follow shared.md's section 3 from step 1 to its end.
