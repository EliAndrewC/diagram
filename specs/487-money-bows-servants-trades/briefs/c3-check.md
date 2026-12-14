<!-- page-load: kind=check -->
# Brief - feature 487, session C3: check and apply

You are a FRESH session for one feature's record checks. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree); the research record's `CLAUDE.md` applies to you above all.

**What moved.** Session S3 wrote the four trades questions (diagram#28), in commits opening `487: `; where the key cap sent it on, its continuation S3b ran before you. Its handoff is `specs/487-money-bows-servants-trades/briefs/handoff.md`: its `## Session S3` section, and its `## Session S3b` section where one is there when you start (the runner starts a continuation before the session queued after it; a continuation section written after you is C3b's), read each with `make lines`; they name the questions, the sections, the keys and the checks S3 ran.

**Not yours:** any unit outside those handoff sections (queue 1's and queue 2's units, or another feature's, may be owed in this tree; leave them alone).

## The procedure (check, apply)

1. `make record-owed` names every unit the delta owes. In ONE message, in the FOREGROUND, dispatch one agent per owed unit of yours, each from its own bundle and naming its own MANIFEST.md. Four or more of one check go as ONE `check-wave` workflow; where the Workflow tool is not in your tools (a headless page session, as queue 1 found), launch them by hand with `WAVE_OK`.
   - quote-check: `make check-bundle Q=<n> FOR=quote-check`, after `make quote-verbatim Q=<n>`. Scans and two-column PDFs go with `IMAGES=`, rendered from the archive copy at the hash and PDF page the handoff gives (S3's own renderings are gone): Hirai's Table 6 (rendered page 7, journal p. 27), the two-column Saito, Hinata and Ueno pages (the pass read them one column at a time), the Chinese Repository's Canton lines (broken OCR), and any other the handoff names. A passage quote-verbatim leaves NOT-CHECKED is read on its image.
   - source-reader: on each new note, `make check-bundle KEY=<k> WHOLE=1` - only where S3 did not already run it (its handoff says).
   - source-applicability: on each new registry write-up, `make check-bundle KEY=<k>`.
   - record-format and intro-check where owed; translation-check on each pair `make translation-owed` names.
2. Run `make apply-edits FROM=<each output_file>`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Then `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and answer each check with `make record-checked`. Commit each fix with a message opening `487: `.
3. Re-check once only what moved. A check's third round on one subject goes to the round arbiter first, on that round's own trigger (`make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"`). In queue 1 a ruling recorded in the coordinator's tree did not lift the round cap in this tree, and C1 closed the units through `make arbiter-ask` (`ask:487-source-reader-0360-cap`, in `briefs/c1-checks.md`): where a ruled round is still refused, do the same, and name the refusal in your last line. Do not push.
4. Append one line per check to `specs/487-money-bows-servants-trades/briefs/c3-checks.md` with `make append` (create it if absent), then a last line `STILL OWED:` naming anything left. Your last message is one paragraph.
