<!-- page-load: kind=check -->
# Brief - feature 454, session C7: check and apply

You are a FRESH session for one part of one feature. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree); the research record's `CLAUDE.md` applies to you above all.

**What moved.** Session S7 settled what C6 left owed on 0354, 0355, 0357 and 0358, and on the glossary terms they use, in commits opening `454: `. Its handoff is `specs/454-distance-and-traded-goods-prices/briefs/handoff.md` (its `## Session S7` section, read with `make lines`), which names the questions, keys, term files, page images and the Yurihama text file.

**Not yours:** any unit outside that handoff section (another part of this feature, or another feature, may be owed in this clone; leave it alone). The archive's .doc decoding is builder task 454 T11, not yours.

**Also owed to this session:**
- The glossary term files S7's handoff lists, read by no check so far (record-format cannot open a term file): one record-format agent from `make check-bundle Q=0358 FOR=record-format EXTRA="<the term files>" NOT_OWED_OK="454 S7 item 2: glossary wordings no check has read"` (on 0358's bundle, or on whichever question's `make record-owed` already owes), told to rule on the definitions in the EXTRA files as well.
- The Yurihama text: until T11 lands, every bundle that reads `yurihama-tanbaya-sengokubune` carries S7's decoded file with `EXTRA=` (the arbiter: "so the next bundle carries the text, not a scratch extraction"); say its sha in the dispatch.

## The procedure (check, apply)

1. `make record-owed` names every unit the delta owes. In ONE message, in the FOREGROUND, dispatch one agent per owed unit of yours, each from its own bundle and naming its own MANIFEST.md. Four or more of one check go as ONE `check-wave` workflow.
   - quote-check: `make check-bundle Q=<n> FOR=quote-check`, after `make quote-verbatim Q=<n>` (page images with `IMAGES=` for scans); 0358's must include the intro "In Rokugan the koku …", which round 3 did not judge;
   - source-reader: on each new or changed note, `make check-bundle KEY=<k> WHOLE=1`;
   - source-applicability: on each new registry write-up, `make check-bundle KEY=<k>`;
   - record-format and intro-check where owed, and the glossary read above; translation-check on each pair `make translation-owed` names (0357's yurihama #1, the 丑２日 line, among them if S7 changed it).
2. Run `make apply-edits FROM=<each output_file>`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Then `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and answer each check with `make record-checked`. Commit each fix with a message opening `454: `.
3. Re-check once only what moved. A check's third round on one subject goes to the round arbiter first, on that round's own trigger (`make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"`); a subject the arbiter has already ruled on at a round (its rows in `specs/454-distance-and-traded-goods-prices/arbiter.jsonl`) takes the next round's trigger. Do not push.
4. Append one line per check to `specs/454-distance-and-traded-goods-prices/briefs/c7-checks.md` with `make append`, then a last line `STILL OWED:` naming anything left. Your last message is one paragraph.
