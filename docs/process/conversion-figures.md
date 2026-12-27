# The conversion's run figures, written by the session after its close-out

Load this file when: you are the session closing a process-decision conversion
(`docs/process/procedures/process-decision-conversion.md`) and its close-out's checks are done. Its close-out names this file at
that step; the step was moved here whole from it when it neared the 20,000-byte bar (500 T10).

The run's figures (485 T23; the GM's gate of 2026-12-13: the citation trials' results go to him, and the rollout to the other
decisions waits on his go): the session writes `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/<date>/citation-trials/<IDENT>.md` with the run's
working minutes (`make spent TASK=` prints them), its elapsed minutes from brief to close-out, waits included and named so, and its
tokens (the builder's and each close-out dispatch's), the sites found, those left uncited (with why), the sites
missed (found later by a check or a review, each with what found it), the duplicates and how each was cited, and each change the run shows this
procedure needs, read from the source notes' site list and the hand-in. A run whose figures are missing is no trial result.
The session commits it and each procedure change apart from the hand-in (485 T32).

- The same commit writes the trial's paragraph as a file of its own, `docs/process/audits/citation-trials/<feature>-T<n>.md` (500
  T89: two close-outs at once met at one place of `docs/process/audits/citation-trials.md`, the entry it belongs to), the figures' directory named whole and the
  trial's number the task line's own (495 T67); the session judges the trial there afterwards.
- In a pool tree held for the close-out they are written beside its record, the checks being over, and staged by the step after both; their
  minutes end there, the record's own two or so left out.
- Pitfall: a missed site is known only after the close-out's checks and the claims triage, so the figures are written last,
  and a site found after it is added to the file with what found it.
