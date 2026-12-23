<!-- page-load: kind=assertions -->
# Brief - feature 520, martial training and sword care (diagram#59 Q1 and Q2). Session S1: write

You are a FRESH session for the record edits of one queue. Work in this tree (`/diagram/.worktrees/pages8`). The research record's `CLAUDE.md` applies to you above all, along with `research/money-requests.md`.

**FIRST, read `specs/520-money-martial-arts-learning-and-printing/briefs/shared.md` whole**: the machine, the other queues, the rules of a figure and the procedure (its section 3) bind you and are not repeated here. Then `request.md` beside `briefs/`, section "diagram#59, verbatim", its opening and its parts 1 and 2. With those and this brief you need not read the spec or plan. Your queue's letter is `a`; your handoff is `specs/520-money-martial-arts-learning-and-printing/briefs/qa-handoff.md`.

**What is asked.** Each part and each figure gets its verdict, in the region order given, by period, place, grade and kind. Every question names what is empty:

- **Q1**: "Sword schools: what did entering a school cost (the entrance gift, *sokushu*), and monthly tuition, in a city dojo and a domain school?" Figure: "sen at entry; sen per month." Region order: "Japan first, then China (martial-arts teachers)."
- **Q2**: "Licenses: what did each grade cost (the certificate, the gifts to the master, the banquet), up to full transmission (*menkyo kaiden*)?" Figure: "sen per grade." Region order: "Japan first."

**Canon beside the history** (for the HANDOFF ONLY; no fragment quotes it). The issue's: Q1 "the skilled day; a samurai's stipend"; Q2 "the koku". In `/host-l7r-repo/gm-assistant/webapp/l7r/money/data/ledger.jsonl` and `estimates.jsonl` beside it, and in `/host-l7r-repo/setting/`, read only (figures in sen):

- Q1: the ledger's `wage-skilled-day` (17-34 sen) and the row "foot soldier (okachi / ashigaru) stipend (Kanazawa)" (12,000-13,000 a year); estimates E0429, the entrance gift, 50-200, and E0430, a month's tuition, 20-100. The setting: `l7r.md` l. 1816, 4561, 4619, 4703, 4759, 4970, dojos where samurai train and test themselves, with no fee named; l. 326, a farmer's son trained once a month.
- Q2: a koku by `conversions.json` beside the ledger; estimate E0431, a full license, gifts and banquet included, 2,000-10,000. The setting: no line known. `l7r.md` l. 7545, on schools that pass their texts to one chosen heir, is that file's own note on Japan's history, never quoted as canon.

Say how the history stands to each. Read each line before quoting it, and search again with a bounded `grep -nIiE`.

**Your pass** (leads, not citations), in `specs/520-money-martial-arts-learning-and-printing/passes/`, saved by session P1 in this tree: `a-arms-1-entering-a-school.md`, `a-arms-2-licenses.md` (with their `b` parts), and `a-arms-5-searches-and-leads.md`: its "Traps" above all, and its ranked sources, which are the order you take them in. Where one of these files is missing, say so in the handoff and run its question's pass yourself, by shared.md's section 5, with the leads of `p1-search.md`.

**What other questions hold**, by file, never repeated:

- Q1: 0165 (the halls themselves; "Whether a pupil in the Edo period paid one [a monthly fee] ... no page we read says"), 0166 (domain schools as places), 0367 (a writing school's entrance gifts, festival money and dues; Osaka's Kaitokudo, 5 to 10 monme a year). No question holds a sword school's fee.
- Q2: none. No question holds a license's price.
- Wages 0250, 0275, 0288; coin 0287, 0277.

A question not landed is named if your tree has it, else it goes under `WAITS ON:`.

**Two archive searches are owed: KEY=520a-1 (Q1), 520a-2 (Q2)**; `briefs/launch.md` has the commands and says whether the hold is ON: while it is, run neither. While one is owed, the SILENT and NOT ATTESTED of its question are PROVISIONAL.

**Keys other trees held on 2026-12-23**: `bukka-kakiage-1-1842-ndl-2587571` and `bukka-kakiage-2-1842-ndl-2587572` (`pages6`), `bukka-kakiage-2-1842-ndl-2587574` (`pages5`), `bukka-kakiage-3-1842-ndl-2587573` (`pages3`), Edo's price returns of 1842, and `horimono-saiku-hikae-1862-ndl` (`pages10`), an Edo metal engraver's notebook. Look first whether your tree has each. If so, cite it, adding your addresses if shared.md's section 1 finds no holder, else `FOR THE MERGE:`. If not, reserve no second key: put its lines under `WAITS ON:` with the passages, and call nothing SILENT that one of them answers.

**Watch for**: a gift "at will" read as a fee; a wrapped sum of gold whose coin is not said; a license's fee told by a later school of its own past; *bu* as a coin, a length and a tenth; a polish that holds a new scabbard; an armorer's quote for a new suit read as a repair; prices of the arms rush of 1853 to 1867.

**How each is answered.** Q1: Open with what a beginner paid on entering, in days of work, then a month and a year, a city hall before a village one and a domain school, then China. Q2: Open with the whole way to full transmission in days of work, one school at a time, then grade by grade, then what each sum held.

**The searches' hits**, sorted in your handoff (shared.md, section 3, step 6), on 2026-12-23, by a script over the visible text of every page tree's questions. Q1: 0138 0164 0165 0166 0170 0203 0373 0375 0376; terms `\bdojo\b|道場|sword(smanship)? (school|teacher|master|lesson)s?|fencing|martial|束脩|sokushu|入門料|武芸|剣術`. Q2: none; terms `menkyo|免許|目録|皆伝|kaiden|印可|transmission|licen[cs]es? (in|of|from) (a|the) (school|master|art)`. New questions written since are sorted too.

## Your items

1. **Q1** (diagram#59), a NEW money question, its title asking what a reader would ask.
2. **Q2** (diagram#59), a NEW money question.

Either, if over the cap, splits into Japan and China, or along the things it names; both splits fit your four. A comparative question, if a pass read another society's fencing lessons or armor repairs, is one for the queue and goes to your continuation or to S2.

**New registry keys**: ten at most, in the pass's order, shared between your two questions so that neither waits whole for the continuation; every source left goes to it with its passages. No finding is dropped for the cap.

Implementation-check terms: Q1 `sword school|dojo fee`, Q2 `menkyo|license.{0,20}school`.

Then follow shared.md's section 3 from step 1 to its end.
