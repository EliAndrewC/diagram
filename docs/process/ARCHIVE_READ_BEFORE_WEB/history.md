## 2026-10-02: the archive is looked in before the internet (309, amendment 1)

- **Weighed**: whether the research procedure, once the project kept a copy of each page it cites, says where a pass starts (309
  `request.md`, amendment 1; its spec's FR-015 and FR-016).
- **Taken**: `local_before_web`: the lookup, `make archive-find`, is the first step of a research pass, named in the page-session rules, the
  research index and the reading agents' contracts. The GM's ruling.
- **Reopens**: a ruling of the GM's.
- **Measurements**: none of its own; what sessions then did is in the 2026-10-10 entry on web searches.

## 2026-10-02: a fetch of a held page is told of the copy (312 T40)

- **Weighed**: the citation rules that no tool held, each to get one: a mechanical check where one can be made, else a check the record
  gate owes (312 spec, FR-005).
- **Taken**: `held_fetch_told`, on the fetch hook, for the rule that the archive is looked in before the web (the inventory's row 34, in
  `docs/guidance/research/research-doctrine/part-3.md`).
- **Reopens**: a route by which pages are fetched that the hook does not read.
- **Measurements**: none of its own.

## 2026-10-10: the archive behind a page a script cannot read (376, plan D4)

- **Weighed**: what a script does with a page it cannot read, once the measurement showed that `make quote-verbatim` read no PDF and
  that the page cache went straight to the web (376 `research.md` R2). What it could not read went to quote-check to fetch: 512 of that
  agent's 775 fetches of held pages were PDFs.
- **Taken**: `live_first_in_scripts`, its seven days being the page cache's (288 `plan.md`, D7), and `archive_confirms_only`.
- **Rejected**: the archive's text kept in the page cache: the cache holds what was fetched (plan D4).
- **Reopens**: a change that makes a verdict lose ground, a VERBATIM or READABLE lost or a new NOT-ON-PAGE or NOT-READABLE, which plan D5
  calls a bug.
- **Measurements**: 376 `research.md` R2, five questions before and after: 41 passages became VERBATIM, 39 from NOT-CHECKED and 2 from
  UNFETCHABLE. 4 went from NOT-CHECKED to UNFETCHABLE, one PDF now asked for and refused.

## 2026-10-10: web searches measured, and no guard put on them (376, FR-005 and FR-006)

- **Weighed**: whether sessions and agents search the web before looking locally, or for what the record already answers, each gap the
  measurement found to get a tooling fix (376 `spec.md`, FR-005 and FR-006).
- **Taken**: no fix for web searches: `local_before_web` stays an instruction.
- **Rejected**: a guard on web searches: the measurement found no gap for one to close.
- **Reopens**: in the span of the last 50 landed tasks, the sessions and agents that searched the web for research with no local search
  first, each taken as a task of its own, come to more than a tenth of those tasks (a GUESS; the share is an upper bound).
- **Measurements**: 376 `research.md` R2, over the calls made since the archive landed on 2026-10-02: all 23 main sessions that had
  searched the web had looked locally before their first web call, and 618 of the 625 agents that went to the web started from a bundle.
  None of 227 searches (207 by agents, 20 by main sessions) matched a record question's heading.

## 2026-10-10: an agent's own first fetch of a held page (376 T07)

- **Weighed**: the 14 held pages that ad-hoc agents fetched for themselves, which the change to the scripts does not reach (376 plan D6);
  how to reach those agents: by each agent's instructions, or by a refusal on the fetch.
- **Taken**: `held_page_read_first`, with `second_fetch_live` for an actor that needs the live page and `each_actor_first` to tell the actors
  apart. The GM asked in 376 `request.md` that existing findings be searched before new research. The reason is in `why.md`,
  at `held_page_read_first`, as is the reason for its limit to pages with readable text; the guard's first version (80d893b8fc) drew
  that limit, though the old `decision.md` did not state it.
- **Reopens**: the trigger of `ident.json`.
- **Measurements**: 376 `research.md` R2, over the calls made since the archive landed on 2026-10-02: 946 of agents' 1,213 web fetches
  were of held pages, and 572 of those were PDFs read through a summary. Since the guard, a run over the transcripts still kept, 2026-12-22:
  - `measurements/results/2026-12-22T22-57-16Z/`: 318 refused fetches by 167 actors, 2026-12-13 to 2026-12-22. The same actor fetched 139 of the pages again (44%)
    and named the archived text in another call for 162 (51%); for 53 it did neither. Of the 280 refusals in the span of the last 50
    landed tasks, 122 were fetched again (44%); the guard log holds the same 280.

## 2026-10-30: one command for both local searches (447, amendment 3)

- **Weighed**: whether a pass runs the search by meaning, the search by text, or both through one command (447 `spec.md`, amendment 3).
- **Taken**: `local_before_web` names one command, `make research-search`, which runs both over the record and the archive and prints
  each source once; the research-pass contract runs it before any web search (FR-A3-3). The reason is in `why.md`, at
  `local_before_web`. `make archive-find` still answers whether one page is held.
- **Rejected**: weighing the local search against the web's cost: the GM ruled that finding things locally first is good whatever the
  figures (447 `request.md`, amendment 3).
- **Reopens**: a kind of source in the record or the archive that the combined search does not read.
- **Measurements**: none of its own.

## 2026-11-23: a bot-check page is no page (449 T345)

- **Weighed**: a saved page that was the host's challenge, for which `make quote-verbatim` reported every passage of one source
  NOT-ON-PAGE though the archive's capture held them. The task named two ways: fetch the page again, or prefer the archive's capture
  to a cached challenge.
- **Taken**: `live_first_in_scripts` counts a challenge as a page that cannot be read, so the archive's text is read behind it.
- **Reopens**: a real page taken for a challenge, or a challenge whose words the check does not know.
- **Measurements**: none of its own.

## 2026-12-07: a row is not a copy (454 T17)

- **Weighed**: the notice given for a scan whose row in the archive said it could not be reached and held no bytes, while a task waited on
  that scan.
- **Taken**: `held_fetch_told` counts as held a row that names a capture or a downloaded copy, never one that says unreachable.
- **Reopens**: another kind of row that holds no copy.
- **Measurements**: none of its own.

## Where the code and the text disagreed at the close-out (502 T61, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `best_of` in `judge.rs` (511 T01): decided: "a quotation confirmed there but never sunk".
- **Taken**: the text stands, decided before the conversion ("a quotation confirmed there but never sunk"), and the code is to follow, filed as 511 T01.
- **Rejected**: the text brought to the code: it would accept what the faults do: a sound quotation whose words the archive's extraction split is reported NOT-ON-PAGE and then NOT-READABLE, which quote-check takes as given.
- **Reopens**: in the span of the last 50 landed tasks, the quotations missing from a live first link and from an archived second link that a
  check by hand finds on one of the pages, each taken as a task of its own, come to less than a twentieth of those tasks (a GUESS; the
  share is an upper bound) (511 T01).

## Where the code and the text disagreed at the close-out (502 T61, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `CachedPages.get` in `pages.rs` (511 T05): in cache-only mode a page the archive holds comes back NOT-CACHED with no archived text.
- **Taken**: the text stands, decided before the conversion ("the live page first, the archive's text when it cannot be read"; 376 plan D4 gives it to a check bundle's `pages/`), and the code is to follow, filed as 511 T05.
- **Rejected**: the text brought to the code: it would accept what the fault does: a checking agent is told to fetch a page the archive already holds, and its first `WebFetch` is then refused.
- **Reopens**: checkers given a bundle's archived text for an uncached page pass quotations that the live page, fetched by hand, no longer carries (511 T05).

## Where the guidance and the text disagreed at the close-out (502 T61, the search of the record)

- **Weighed**: the guidance brought to the text, against the text to the guidance, for what process-drift found in three files: row 34 of `research-doctrine/part-3.md` (519 T46), the research rules in `research-doctrine/part-4.md` (519 T47) and the Research section of `page-session-rules.md` (519 T48). Each starts a pass with `make archive-inbox` then `make archive-find`, with no search of the record.
- **Taken**: the text stands, decided before the conversion ("The project's existing research and its source archive are searched before new research goes to the web"), and the guidance is to follow, filed as 519 T46, 519 T47 and 519 T48.
- **Rejected**: the text brought to the guidance: it would accept what the faults do: a session, a headless page session among them, goes to the web for what a question page of the record already answers.
- **Reopens**: `make archive-find` is shown to return the matching question pages of the record as well as archived texts (519 T46); passes that searched the record's question pages first are found to have gained no source or finding the archive search alone had not given them (519 T47); page-session briefs are shown to list, for each item, the record's existing findings on it (519 T48).

## 2026-12-28: the page cache's text is a held text (S2004)

- **Weighed**: a capture whose words stand in `page-cache-text.txt`, which the refusal and the scripts' reader passed over: both opened
  `text.txt` alone.
- **Taken**: `held_page_read_first` and `live_first_in_scripts` read both files through one function, `held_texts` in
  `rust/guard/shared/base/src/cited_url.rs`. Where a capture holds both, the refusal names both and a script reads the two together.
- **Rejected**: `text.txt` first and the other only where it is missing: the capture 4a/4a309a60f4dd holds both, its `text.txt` is a page
  that says there were no search results, and the prices the record cites are in the other.
- **Reopens**: a capture that keeps its words in a third file.
- **Measurements**: 2026-12-28, the manifest's rows joined to the store's files: 62 captures hold a `page-cache-text.txt` that is not empty. In
  55 it is the only text (36 of rows marked unreachable, 18 partial, 1 a copy of the GM's); 7, all partial, hold both files.
