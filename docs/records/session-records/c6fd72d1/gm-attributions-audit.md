# Audit: attributions of a ruling to the GM in the research record

Read-only, at commit c693e6ddcb of `/diagram/.clones/diagram-backlog`, 2026-11-24. Scope: every HTML comment in `research/questions/*.html` matching "the GM's ruling / catch / word / decision" (singular or plural): 180 comments on 112 pages (the line-based grep in the brief finds 177; three more span lines). Records and the claims index were read at HEAD; the pages were read from the working tree, where the other worker had uncommitted edits to 0014 and 0284 (rows 10, 178, 179: line numbers may differ from HEAD).

## Summary

**Counts (180 comments).**

| class | n | what it means here |
|---|---|---|
| BACKED | 57 | his words are in a `request.md`, `gm-request.md`, a verbatim rulings file or `docs/gm-rulings.md` |
| BACKED-2 | 11 | his words are quoted verbatim only in a session-written record of the time (a commit message, `tasks.md`, `ranking.json`, the retired rule file) |
| MIXED | 4 | one half backed, one half not (rows 33, 76, 140, 171) |
| PARAPHRASE | 5 | recorded words exist; the comment says more or other (rows 6, 80, 110, 146, 162) |
| UNBACKED | 74 | no recorded words: 37 where a commit of the day names the GM in the session's wording, 16 where only the retired rule file's "(GM date)" tag stands behind it, 19 with nothing found, 0006 (disowned) and 0222 (circular) |
| NOT A RULING | 4 | a catch or a question (rows 4, 91, 96, 103) |
| POINTER | 25 | sweep, REMOVED and fold comments that name rulings by date and state no rule |

**The unbacked and paraphrased attributions that something rests on, most consequential first.** Code was checked by joining `dev/claims-index.json` (at HEAD) on each such page and reading the claims that state the attributed rule.

1. `0006.drawing.html:41`, "dry plots are rectangles laid out against the canal" - disowned by the GM today. `rust/phases/src/field/dry.rs:87` and `:593` claim it from that block and the hamlet's dry-field stage enforces it. Label: reconstruction.
2. `0173.drawing.html:12`, "counted in the surrounding village districts, not in the city's own three thousand" (2026-07-19, in quotation marks) - not his words as quoted; the sense is `budgets.md:363`, which his ruling of today overrode (`docs/gm-rulings.md:90-91`: the 3,000 include the estates). The block ("The people of an estate are not counted in the city") and the page's Evidence line ("setting-canon ... tallied outside the city") still say the old thing; `rust/mode_a/src/place.rs` claims the new one (CANON; verdict MISLABELED in the index). Today's entry restated page 0001, not this page.
3. `0222.drawing.html:16`, "Inari ... the ordinary rural dedication (GM 2026-09-20)" - circular: the page cites `docs/building-programs.md`, whose CANON claim "dedication knob" cites the ruling. No words found; that day's record concerns Bishamon at Hoshigaoka, and "Inari stays the default" is a commit's phrase (bdcde5a5e).
4. `0100.drawing.html:9`, no part of a tub glyph in a footprint (2026-07-25/26) - only the rule file's tag. A CANON claim rests on it by name (`rust/mode_a/src/compound/parts.rs:398`, `docs/buildings.md:265`) and `rust/mode_a/src/audit/checks.rs::tubs_in_buildings` enforces it.
5. `0039.drawing.html:7`, "everything on these maps is drawn at its true size" (2026-07-21) - a commit of the day in session wording; the page labels it a decision. A CANON claim (`docs/buildings.md:14`) and `docs/usage.md:22` repeat it as his; rows 63, 125 and 131 lean on the same audit. His later recorded words allow enlargement for legibility as a convention, so the absolute form says more than he is on record saying.
6. Hamlet rules the code enforces whose block has no source, only reasoning plus the attribution: `0019.drawing.html:9` (reed fringe on the waterward flank; `rust/phases/src/waterward.rs`), `0060.drawing.html:26` (a drain's head as narrow as a delivery tail), `0029.drawing.html:36` (yard and beds turn with the house; its quotation is found in no record though 2026-09-26 is inside the request.md era). By contrast `0054.drawing.html:21` (swept bends; `course.rs`, `field/channels.rs`) and `0081.drawing.html:21` (no lane across row crops; `driver/check.rs`) carry footnotes of their own, so only the attribution is loose there.
7. Statements about the SETTING whose only ground is the attribution: `0220.html:8` (arch counts 1, 3 or 7, seven "most of all"; the comment admits the notes hold no line) and `0220.drawing.html:23`; `0185.drawing.html:33` ("the setting is more attentive to its peasantry"); `0156.drawing.html:30` and `0193.drawing.html:36` (burakumin inside the wall, undated); `0155.drawing.html:8` (a gated compound is a granted right; the "setting notes" it also cites were not found); `0142.html:21,37`; `0138`/`0140` (lineage compounds); `0181.drawing.html:41` (2.8% of a capital outside its wall; "a few hundred AT MOST" found nowhere; the Evidence line calls it setting-canon); `0002.drawing.html:15` (Hirameki's history).
8. `0241.drawing.html:6`: the Evidence line says "the rulings are the authority, not a source" for the placard, frame and outlier rules; none of its three dates has recorded words.
9. Quotation marks around the retired rule file's own headlines, read as his words: rows 50, 63, 87, 100, 109, 153.
10. Backed ruling, unbacked application: rows 127, 152 and 159 apply "only modern" to records the pages themselves call undated, and 152 words that as his ruling; the hamlet_burial knob lost its second value on it.

**Is 0006 typical or rare?** Typical in form, rare in consequence. For 0006 the route was traced: the session-written rule file tagged a rule "(GM 2026-07)", feature 229's audit copied the tag, and the 292 sweep (2026-09-30) made it "the GM's ruling"; the pages' own REMOVED comments say the other early rulings came the same way, which was not traced row by row. Of the 81 rule-stating rows dated before September, 1 has a request file behind it; 9 have a verbatim quotation in a commit, task or rule file of the day; 35 have a same-day commit naming him in the session's words (something was said; the sentence is the session's, and often what he said was a catch on one map); 36, 0006 among them, have a rule-file tag, nothing, or a paraphrase. Of the 63 rows dated September or later, 58 are backed. But most code-enforced hamlet rules among the unbacked carry a source or physical reasoning of their own; a rule standing on the attribution alone, as 0006 did, is the exception (items 1-6).

**Not searched.** Session transcripts and GitHub issue #18 itself; the commit that introduced each comment (pickaxe run for 0006 only); the rule files' history before their last version; gm-assistant's git history; code enforcement outside the claims index (the parked hamlet stages in `rust/parked/` have no claims there, so homestead rules such as 0029, 0030 and 0071 could not be joined); labels marked `~` are matched mechanically to the Evidence line and unverified. Near-twins outside the four words were not audited: about 60 more comments ("the GM ruled on", "the GM's rule of", "the GM's doctrine of", "the GM's correction", "GM 2026-..."), and CANON claims citing a GM ruling from elsewhere (`rust/phases/src/seat/margins.rs:426`, 2026-08-28; `docs/buildings.md:117`, 2026-07-25).

## How each class was decided

- Records searched: `specs/*/request.md` (267), `specs/*/gm-request.md` (28), `specs/269-research-backfill/rulings-2026-09-28.md`, `specs/280-modern-only-sweep/rulings-2026-09-29.md`, `docs/gm-rulings.md`, `/host-l7r-repo/setting/l7r.md` and `budgets.md`, gm-assistant `setting/*.md`, `specs/*/gm-review.jsonl`; then `git log --all` messages (18,823 commits) by date and subject, the rule files as of ecd8671da1^ (`.claude/skills/diagram/settlements*.md`, `SKILL.md`, `buildings.md`), and `specs/229-rule-files-into-research/audit/`.
- Only a verbatim quotation counts as his words. A session's sentence saying "GM ruling:" is UNBACKED, with the sentence's location given; repetition in `docs/` or `rust/` is counted as what rests on it, never as backing.
- The 2026-09-28 rule ("eliminate anything which is only modern") backs 39 comments; in each, WHICH things are modern-only is feature 280's finding, not his.
- Label column: an item tag on the block's line where there is one; else label words in the block's own text; else `~label`, the Evidence-line item that best matches the block's heading (mechanical); else untagged.

## The full table

The table's 180 rows stand in parts within the 20,000-byte bar (484 T39), each under the table's own header; a row is cited
by its number, which the parts keep.

- [rows-001-030.md](gm-attributions-audit/rows-001-030.md): rows 1 to 30
- [rows-031-059.md](gm-attributions-audit/rows-031-059.md): rows 31 to 59
- [rows-060-090.md](gm-attributions-audit/rows-060-090.md): rows 60 to 90
- [rows-091-124.md](gm-attributions-audit/rows-091-124.md): rows 91 to 124
- [rows-125-156.md](gm-attributions-audit/rows-125-156.md): rows 125 to 156
- [rows-157-180.md](gm-attributions-audit/rows-157-180.md): rows 157 to 180
