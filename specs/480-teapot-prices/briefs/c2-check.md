<!-- page-load: kind=check -->
# Brief - feature 480, session C2: check and apply

You are a FRESH session for one feature's record checks. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree); the research record's `CLAUDE.md` applies to you above all.

**What moved.** Session S2 settled what C1 left owed on the teapot question (0359) in commits opening `480: `: round 3 of three checks on C1's round-2 edits, the translation of Oishi's 諸民, a definition (or an absence note) for 'fire-colored' (火色), and the 0273/Takabe date. Its handoff is `specs/480-teapot-prices/briefs/handoff.md` (its `## Session S2` section, read with `make lines`), which names the questions and keys.

**Not yours:** any unit outside that handoff section (another feature may be owed in this tree; leave it alone). C1's checks of S1's work are done: re-check only what S2 moved.

## The procedure (check, apply)

1. `make record-owed` names every unit the delta owes. In ONE message, in the FOREGROUND, dispatch one agent per owed unit of yours, each from its own bundle and naming its own MANIFEST.md. Four or more of one check go as ONE `check-wave` workflow.
   - quote-check: `make check-bundle Q=<n> FOR=quote-check`, after `make quote-verbatim Q=<n>` (page images with `IMAGES=` for scans);
   - source-reader: on each new note, `make check-bundle KEY=<k> WHOLE=1`;
   - source-applicability: on each new registry write-up, `make check-bundle KEY=<k>`;
   - record-format and intro-check where owed; translation-check on each pair `make translation-owed` names.
2. Run `make apply-edits FROM=<each output_file>`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Then `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and answer each check with `make record-checked`. Commit each fix with a message opening `480: `.
3. Re-check once only what moved. A check's third round on one subject goes to the round arbiter first, on that round's own trigger (`make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"`). 0359's record-format, translation-check and source-reader reached round 3 in S2, so a further round of any of them goes to the arbiter first, on the round the trigger names (`make arbiter-bundle BATCH=1` lists every owed trigger). Do not push.
4. Append one line per check to `specs/480-teapot-prices/briefs/c2-checks.md` with `make append`, then a last line `STILL OWED:` naming anything left. Your last message is one paragraph.
