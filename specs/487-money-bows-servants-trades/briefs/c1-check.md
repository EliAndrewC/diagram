<!-- page-load: kind=check -->
# Brief - feature 487, session C1: check and apply

You are a FRESH session for one feature's record checks. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree); the research record's `CLAUDE.md` applies to you above all.

**What moved.** Session S1 wrote the bows question (diagram#26) and may have changed 0263's answer on the 1736 wages, in commits opening `487: `. Its handoff is `specs/487-money-bows-servants-trades/briefs/handoff.md` (its `## Session S1` section, read with `make lines`), which names the questions, the sections and the keys.

**Not yours:** any unit outside that handoff section (another feature may be owed in this tree; leave it alone).

## The procedure (check, apply)

1. `make record-owed` names every unit the delta owes. In ONE message, in the FOREGROUND, dispatch one agent per owed unit of yours, each from its own bundle and naming its own MANIFEST.md. Four or more of one check go as ONE `check-wave` workflow.
   - quote-check: `make check-bundle Q=<n> FOR=quote-check`, after `make quote-verbatim Q=<n>` (page images with `IMAGES=` for scans: Yukutake's table 8 is one);
   - source-reader: on each new note, `make check-bundle KEY=<k> WHOLE=1`;
   - source-applicability: on each new registry write-up, `make check-bundle KEY=<k>`;
   - record-format and intro-check where owed; translation-check on each pair `make translation-owed` names.
2. Run `make apply-edits FROM=<each output_file>`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Then `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and answer each check with `make record-checked`. Commit each fix with a message opening `487: `.
3. Re-check once only what moved. A check's third round on one subject goes to the round arbiter first, on that round's own trigger (`make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"`). Do not push.
4. Append one line per check to `specs/487-money-bows-servants-trades/briefs/c1-checks.md` with `make append` (create it if absent), then a last line `STILL OWED:` naming anything left. Your last message is one paragraph.
