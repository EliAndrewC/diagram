<!-- page-load: kind=check -->
# Brief - feature 488, session C1: check and apply

You are a FRESH session for one feature's record checks. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages2`, the second pages tree: where any rule you were given names `/diagram/.worktrees/pages`, read this tree); the research record's `CLAUDE.md` applies to you above all.

**One archive search at a time on this machine** (its model takes 1.1 to 1.4 GB; several research sessions run at once today): run every `make research-search` and `make semantic-find` as `flock /home/agent/.cache/l7r-archive-search.lock make ...`; where a guard refuses `flock`, run it without and say so in the handoff.

**What moved.** Session S1 wrote the four horse questions (diagram#29) in commits opening `488: `, and recorded again two of its pass's ledger rows (komonjokan.net, Kawamoto). Its handoff is `specs/488-money-horses-arms-street-food/briefs/handoff.md` (its `## Session S1` section, read with `make lines`), which names the questions, the sections and the keys. Where the key cap sent work on to S1b, S1b's section is C1b's, not yours.

**Not yours:** any unit outside that handoff section (another feature may be owed in this tree; leave it alone).

**Read against.** Each question quotes the issue's canon line as the issue's and the setting's horse prices (`/host-l7r-repo/setting/l7r.md` lines 6327-6355) as the canon's, never applied to a figure; the comparative rows (Lucca, Marseille, the Regency carriage horse) never answer a Japanese or Chinese figure; the ox and the late Sengoku warhorse each carry their own verdict and lift none; where an Edo price stands beside a laborer's day, both Edo wages (0250's Mitsui laborer, 0275's tobi) stand beside it.

## The procedure (check, apply)

1. `make record-owed` names every unit the delta owes. In ONE message, in the FOREGROUND, dispatch one agent per owed unit of yours, each from its own bundle and naming its own MANIFEST.md. Four or more of one check go as ONE `check-wave` workflow.
   - quote-check: `make check-bundle Q=<n> FOR=quote-check`, after `make quote-verbatim Q=<n>` (page images with `IMAGES=` for scans: Kawamoto's 1813 feed bill, Kubota's pp. 121-133, Rockhill's footnote are among them);
   - source-reader: on each new note, `make check-bundle KEY=<k> WHOLE=1`;
   - source-applicability: on each new registry write-up, `make check-bundle KEY=<k>`;
   - record-format and intro-check where owed; translation-check on each pair `make translation-owed` names.
2. Run `make apply-edits FROM=<each output_file>`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Then `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and answer each check with `make record-checked`. Commit each fix with a message opening `488: `.
3. Re-check once only what moved. A check's third round on one subject goes to the round arbiter first, on that round's own trigger (`make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"`). Do not push.
4. Append one line per check to `specs/488-money-horses-arms-street-food/briefs/c1-checks.md` with `make append` (create it if absent), then a last line `STILL OWED:` naming anything left. Your last message is one paragraph.
