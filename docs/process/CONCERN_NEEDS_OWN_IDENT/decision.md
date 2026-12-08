# CONCERN_NEEDS_OWN_IDENT: when a concern needs its own process decision

## The decision

When a new concern - a reviewer note, an incident, a setting being added or changed - falls under no existing process decision and needs an ident of its own, with its own directory. A changed rule (not a changed value) is already a new ident by the convention (`docs/process/process-idents.md`, "The ident names the decision, not its outcome"); this decision is the wider question of where one decision ends and another begins.

**No procedure yet** (spec FR-015): there is no rule, checklist or tool for this decision, and none is invented ahead of a case.
It is to be revisited when the first case arises - its one trigger, an `event` (`ident.json`), which no tool ever finds due, so
the process reviewer that meets the case opens this decision and writes its first procedure here, adding a `history.md` entry.
Until then a judgment made on such a case is the session's, recorded in the case's own task or ruling.

Its siblings: `CONCERN_FITS_EXISTING_IDENT` (when the concern falls under an existing ident) and `IDENT_SPLIT_WHEN_OVERGROWN` (when a decision has grown so far that it must be split). The three are the GM's one set of considerations; a case may answer more than one of them.

## Its motivation

The GM, 2026-12-07 (`docs/process/reviewer-notes.md`, item RN-096; `specs/479-process-idents/request.md`):

<!-- SOURCE: GM NOTES -->
> one of the things that the process reviewer will itself need to figure out is when a decision itself is found to be so involved and involve so many settings or options or aspects of the system that it itself needs to be split up, and then what that involves. So, I guess we can add that to the list of requirements, even if the answer for starters is that we just don't have a process for that yet [...] deciding when something falls under an existing process decision, when it needs its own, and when an existing process decision must be split up is, I guess, a set of considerations around this whole thing.
<!-- END SOURCE -->

Feature 479 records it as three idents, one a question (spec FR-014; plan D23), so that each can take its own procedure, trigger and
measurements when its first case comes, and so that the tooling that later carries one cites it by name (`docs/process/process-idents.md`).
Its label is `UNMEASURED`: no value stands, and there is nothing to measure until a procedure exists.

## Its enforcement and self-assessment

Both `none`, "no procedure yet (FR-015)": with no procedure there is nothing to enforce, and nothing to judge it against. The
first procedure written here declares both (spec FR-018, FR-019).
