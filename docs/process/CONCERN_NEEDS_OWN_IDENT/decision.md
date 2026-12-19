# CONCERN_NEEDS_OWN_IDENT: when a concern needs its own process decision

## The decision

When a new concern - a reviewer note, an incident, a setting being added or changed - falls under no existing process decision and needs an ident of its own, with its own directory. A changed rule (not a changed value) is already a new ident by the convention (`docs/process/process-idents.md`, "The ident names the decision, not its outcome"); this decision is the wider question of where one decision ends and another begins.

**No procedure yet** (spec FR-015): there is no rule, checklist or tool for this decision, and none is invented ahead of a case.
It is to be revisited when the first case arises - its one trigger, an `event` (`ident.json`), which no tool ever finds due, so
the process reviewer that meets the case opens this decision and writes its first procedure here, adding a `history.md` entry.
Until then a judgment made on such a case is the session's, recorded in the case's own task or ruling.

Its siblings: `CONCERN_FITS_EXISTING_IDENT` (when the concern falls under an existing ident) and `IDENT_SPLIT_WHEN_OVERGROWN` (when a decision has grown so far that it must be split). The three are the GM's one set of considerations; a case may answer more than one of them.

## Its motivation

The GM's words: `docs/gm-rulings/part-12.md`, "RN-096: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "one of the things that the process reviewer will".

Feature 479 records it as three idents, one a question (spec FR-014; plan D23), so that each can take its own procedure, trigger and
measurements when its first case comes, and so that the tooling that later carries one cites it by name (`docs/process/process-idents.md`).
Its label is `UNMEASURED`: no value stands, and there is nothing to measure until a procedure exists.

## Its enforcement and self-assessment

Both `none`, "no procedure yet (FR-015)": with no procedure there is nothing to enforce, and nothing to judge it against. The
first procedure written here declares both (spec FR-018, FR-019).
