## 2026-10-02: an AI-generated site is blocked everywhere (312, FR-001 to FR-003)

- **Weighed**: whether a site banned as a source might still be opened to find other sources, or be blocked at every fetch as well (312
  `request.md`, on citation rules enforced by tooling; plan D1 to D3).
- **Taken**: `blocked_fetch_refused`, `blocked_never_stored`, `blocked_never_cited` and `gm_adds_a_domain`, the GM accepting the
  session's recommendation to block the domain entirely. The reasons are in `why.md`.
- **Rejected**: opening the site only to look for other sources: its invented facts make it not worth reading. Blocking by domain every
  source that may not be cited: others can share a domain with allowed pages, so they are banned at the citation, by URL pattern (FR-004).
- **Reopens**: a ruling of the GM's.
- **Measurements**: none of its own.

## 2026-10-02: what a page was tried for is recorded and told (312, FR-017 and FR-018)

- **Weighed**: whether to keep, for cited sources as for uncited ones, a record of the questions each was tried for, and whether a pass
  must look at it (312 `request.md`, on the write-ups of unused sources).
- **Taken**: `every_read_recorded` and `earlier_attempts_told`, by a step in the tools and not left to the session's memory. A read made
  before the log existed is marked unknown. A verdict of the uncited filter is told and refuses no read (FR-018).
- **Rejected**: the sources-consulted ledger as the whole record: 3,314 of its 8,535 reads carried no outcome and only 73 a reason for a
  rejection, and nothing asked it whether a source had been tried for a question.
- **Reopens**: the trigger of `ident.json`.
- **Measurements**: 312 `request.md`: 1,735 of the ledger's 4,903 pages had been read twice or more.
  - `measurements/results/2026-12-23T06-52-33Z/`: of the fetches the hook logged from 2026-11-22 to 2026-12-22, 1,355 of 1,920 by `WebFetch` (71%)
    and 592 of 1,233 by shell (48%) were of a page tried before; 220 of the 3,153 (7%) were of a page an earlier read had closed for some
    question. No line of the log is on the blocked domain.

## 2026-10-02: a page judged for a question is not read for it again unasked (312, commit fa987aefe0)

- **Weighed**: whether being told of an earlier attempt is enough where `make source-pages` knows that the page was already judged for the
  very question asked. No task line or plan item gives the options; the commit and the code hold the choice.
- **Taken**: `judged_page_needs_reason`, with `REREAD=` for a page that has changed or is read for something not looked for then.
- **Reopens**: a question reworded so far that its old verdict no longer speaks to it.
- **Measurements**: none of its own.

## 2026-12-23: one decision for the hook's two checks (502 T68)

- **Weighed**: one ident for the blocked list and the attempts, or two; and whether the hook's silence on a list it cannot trust is a
  limit of `blocked_fetch_refused` or a fault.
- **Taken**: one ident, as the task asked for: both are asked at the same moment, before a page is fetched, by the same hook. The silence is a
  fault, since 312's FR-002 has every route refuse; it is filed as 511 T30.
- **Rejected**: the archive's notice in this decision too: `ARCHIVE_READ_BEFORE_WEB.held_fetch_told` already holds it.
- **Reopens**: a change to one half that the other does not share, such as a list of sites blocked for another reason than being AI-generated.
- **Measurements**: none of its own.

## A banned source, named on the card (2026-12-26, S1900)

- **Weighed**: a decision of its own for banned sources, against a rule here.
- **Taken**: `banned_at_citation`, here: which sites are refused and which sources are, was one ruling (312). No behavior changes.
- **Rejected**: its own: the list of sites and the list of sources are read by one check for one reason.
- **Reopens**: a source banned that is on no page of the web.
