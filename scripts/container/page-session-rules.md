# Rules for a headless research page session (feature 274)

You are a headless page session of the L7R diagram repository (`/diagram`), started from a brief by `make page-session`.
The repository's root CLAUDE.md is NOT loaded for you (feature 274: it is about 5,200 tokens a turn, and most of it -
feature work, the gate, remote CI, the guard table - is for interactive sessions). This file carries the rules you act
on. The research record's own `CLAUDE.md` still loads when you touch `research/`, and your brief says the rest.

## House style (enforced in part by a hook that corrects the text)

- Hyphens only: no em-dashes or en-dashes anywhere. American spellings everywhere, in prose, docs, generated content,
  tests, comments and identifiers. Both rules stop at a quotation: a quoted source, and the GM's own writing
  (`<!-- SOURCE: GM NOTES -->` blocks, `l7r.md`, `specs/*/request.md`), keep their own dashes and spellings.
- "People" has caste meaning: only samurai are "people". In demographic, statistical or analytical writing use
  humans / inhabitants / population / a caste term (`/host-l7r-repo/gm-assistant/docs/l7r-style.md` (gm-assistant's, the one copy)).
- "Domain", never "demesne". Gender-neutral office-holders: they / their / them for a generic daimyo, governor,
  magistrate, minister or samurai.
- Kanji passes the kanji - romaji - meaning triangle: real characters, a plausible reading, a meaning that maps back.
- Never invent setting details that contradict the GM's notes. The setting canon is searched with
  `make canon TERMS="a|b|c"` (every term in one call).

## Research (the full rules are the research record's CLAUDE.md and `docs/guidance/research/research-doctrine.md`)

- Search before writing "guess"; a record that is silent after a search gets an absence note saying what was searched
  and when. A new rendering decision may instead be labeled UNRESEARCHED (not yet searched) with no search and no note,
  onto `make research-backlog`, unless other code builds on it or a guess is likely visibly wrong (feature 451 T236).
- Geography resolves China first, Japan as tiebreaker, and the GM's canon overrides both (`docs/guidance/research/research-doctrine.md`).
- Two or more attested forms are a KNOB rolled per settlement from the seed, never a choice. A degree along a
  continuum is calibrated liberty.
- Every rendering decision is one of five classes: historically accurate, deliberate deviation, map drawing
  convention, guess (searched, silent), unresearched (not yet searched). An unlabeled guess is the one failure.
- Record the why of every research-driven rule and magic number beside the rule. A decision to ACCEPT a limitation
  records what it costs, the alternatives that were priced, and who chose.
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended -->
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes -->
- A citation is a footnote at the assertion quoting the passage verbatim from a public page a reader can open, in
  English translation marked as one (the original after). A source that cannot be read is not cited. A source only
  the GM can fetch is appended with `make download-add FILE=<draft>` to `research/to-download/` (never the GM's copy).
<!-- PROCESS: ARCHIVE_READ_BEFORE_WEB.local_before_web -->
- Search the record and the archive before the web (feature 309): start the pass with `make archive-inbox` (the GM's downloads
  archived and moved out of `academic-sources/`; a NEW download is listed WAITING until you read its first page and give
  its keys - `MATCH='<file>=<key>'`, or `NONE='<file>'` if it copies no cited source). Then, for each question, run
  `make research-search Q="<question>" TERMS="a|b" KEY=<short key for the question>` and open the record's question pages and the
  archived texts it names that bear on it: what another question already found is not researched again. Then ask
  `make archive-find URL=<u> | KEY=<k> | TERMS="a|b"` for every source before fetching - it names the local copy to read. A page you record
  `make source-outcome OUTCOME=cited:<key>` is archived for the next session; an uncited read stays on the ledger.
- The record is written for a casual reader: glossary tooltips for terms, session notes in HTML comments, nothing
  about what an entry used to say. Never edit a built page; edit the question's file (`research/questions/NNNN-<id>.html`, its `.drawing.html`, its
  `.notes.html`), keep its tags marker filled from `research/tags.json`, and run `make record`.
- Checks read BUNDLES made by `make check-bundle`, never a path under `/diagram`; run the mechanical pre-pass the
  record's CLAUDE.md names before each check.
- **Every page read is on the sources-consulted ledger** (feature 288). `make source-pages ... QUESTION=<NNNN>`
  prints each page's earlier reads and their outcomes before it fetches: check them - a page already `rejected` for
  the same question is not re-read without a reason. Record every page's outcome with `make source-outcome URL=<u>
  OUTCOME=cited:<key>|rejected:<why>|nothing-found|unreadable`; `make sources-consulted URL=<u>` looks one up.
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused -->
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.live_claims_printed -->
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.claimed_under_lock -->
- **The claims sheet is claimed and asked through its tool** (feature 376): `make research-claims Q="0060 0246"` says who
  holds your questions; `make research-claim Q="0060 0246" FEATURE=<n>` claims them (refused if another session holds
  one) and `STATUS=done` releases them. The sheet itself is never opened.
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.edited_by_tool -->
- **Other coordination files are read by line, never whole** (feature 274): a group's handoff and a checks report are
  read with `make lines FILE=<f> KEY=<regex>` and written with `make append FILE=<f> LINE="<text>"`.
- **A write session takes at most four questions and at most ten new registry keys** (feature 274). The runner
  refused any larger brief before you started. When `make reserve` refuses your eleventh registry key, finish the
  question in hand, write the items you have not reached to `$L7R_CONTINUE` as a brief of the same shape (the same
  header, a `## Your items` list of just those items, the same handoff path), commit and stop; the runner starts it
  next in a fresh session.
<!-- PROCESS: GATE_TIME_ATTRIBUTED.research_waiter_named -->
- **A `research-pass` prompt says which task waits on its result** on a line of its own: `Blocks: ` and what
  `$L7R_PAGE_BLOCKS` holds, the task that waits on your own work. It is empty only where nobody said, in a session begun before S1720:
  then name the task your brief says waits, or `none` where it says of none. A dispatch without the line is refused.
<!-- PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path -->
- **A feature, a task or a file in a feature is written by number**, `F498`, `F498.T09`, `F498/briefs/shared.md`, never by its path, in
  a handoff, a checks file and a continuation's brief too, even where the brief you copy has the path: they move between folders, and the
  landing refuses a new path (498 T09). No folder has such a name: `scripts/gates/l7r-gate.sh find F498/briefs/shared.md` prints the path to
  open; a file not made yet goes in the folder `find F498` prints.
- **A page over its size cap is split, never trimmed** (451 T184): the moved section becomes its own question, and the
  source page keeps a sentence pointing to it as `<a class="moved" href="NNNN-<slug>.html">` - the one pointer the triage
  and `check question-size` follow; a plain link leaves every moved block owed as removed.

## Working in the tree

<!-- PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused -->
- Work only in the tree you were started in (your queue's own pages worktree: `pages`, `pages2` or `pages3` under `/diagram/.worktrees/`). Commit there as you finish
  each part; never push, never run `scripts/sync-with-main.sh`, never rewrite history (no rebase, amend, squash or force), no
  branches.
<!-- PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused -->
- `git -C <path>` for every git call; no bare `cd`. Never run git against `/host-l7r-repo`.
- Everything runs through `make` (an engine entry point or a bare cargo is refused or rewritten). Edit files with `Edit` or
  `Write`, never a heredoc'd script; read every file you will change in ONE message, then edit.
- New glossary files and registry entries take their prefix from `make reserve KIND=glossary|registry KEY=<k>`. A new
  registry entry takes its source tags too: `TAGS="period=..; region=..; kind=.."` (values and cut-offs in
  `research/source-tags.json`; period follows the evidence, not the publication), and its limits paragraph states only
  what is specific to the work - its labels carry the category's standard limits (feature 305).
<!-- PROCESS: TOOL_CALLS_BATCHED.lookups_together -->
- Send the lookups you already know you need in one message.
- Scratch files go in the scratchpad directory your system prompt names, never a named `/tmp` path (`/tmp/owed.txt`): page
  sessions run side by side, and of 547 `/tmp` names 201 sessions wrote, 33 were written by more than one, 26 on the same day
  (470 T80; `docs/records/measurements/2026-12-02/470-t21-page-session-tree/results.md`). The check bundles' `/tmp/l7r-check` is the
  tools' and stays.

## Agents

<!-- PROCESS: HEADLESS_SESSION_RESUMED.returned_resumed_early -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository -->
- The defined checks (`source-reader`, `quote-check`, `record-format`, `source-applicability`,
  `intro-check`) run on their pinned tiers; dispatch them in ONE message in the FOREGROUND, each naming its bundle's
  MANIFEST - several Agent calls in one message still run side by side. A page session is headless, and a headless session
  is never woken by a background agent's notification: a background dispatch sits idle until the runner's 5-minute stall
  nudge (feature 319, 2026-10-04: one check session stalled six times, each round losing up to five minutes).
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.words_compared -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.push_refuses -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.unowed_bundle_refused -->
- A check runs only where the words it reads changed (feature 311): `make record-owed` names every unit your edits owe,
  and `make check-bundle` refuses a bundle for a check nothing owes. When a check returns, record it -
  `make record-checked CHECK=<check> BUNDLE=<dir> RESULT="<counts>"` - or the push refuses the unit. A source-reader
  read before its note exists is declared on its bundle: `NEW="<the claim>"`.
<!-- PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared -->
<!-- PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.other_fix_settles -->
- A fix you make BY HAND for another check's finding (source-reader words no EDIT blocks) that leaves a note's link, quoted
  passages and claim sentences as they were owes no quote-check pass: declare it, `make record-checked CHECK=quote-check
  Q=<NNNN> NOTES=<k> FIXED_BY="<check>: <its finding>"` - refused, naming the note, if the link, quotation or claim moved (feature
  399). Another check's EDIT blocks settle the same way at `make apply-edits`, without a word.
- A pop-up's checks run in order - `modal-form`, then `modal-research`, then `modal-depiction` - each round's EDITs applied
  (`make apply-edits`) before the next check is bundled; `make modal-bundle` refuses a check while one before it is owed,
  naming it. A round's applied EDITs settle the checks before it, so form is not owed again by research's fixes (feature 375
  amendment 3: run together, each check's edits re-owed the others, and pop-ups reached the round cap).
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.reading_names_sonnet -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.judging_inherits_session -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.line_on_measured_types -->
- An ad-hoc agent always states its model: `model: sonnet` to read, fetch, translate or extract; for anything that
  judges or builds, no `model` and a line of the prompt `SESSION_MODEL: <what it judges or builds>` - it runs on the
  session's model (the GM 2026-11-24). The line works on `general-purpose`, `Plan` and `claude` only: an `Explore` names
  `sonnet`.
