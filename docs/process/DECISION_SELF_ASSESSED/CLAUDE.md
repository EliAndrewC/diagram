How a process decision is judged is declared apart from how it is enforced, and no one hand both measures and judges it

A decision is judged when it is measured again or tuned. A judgment by checklist is a run under the decision's `assessments/`; its
steps are in `docs/process/process-idents/part-2.md`.

- `declared_apart`: `ident.json` declares how the decision is enforced and, separately, how it is judged. `check process-idents` refuses
  either one missing. Enforcement may be `none` with its why; in the new layout the self-assessment may not. Instead: name the tool,
  the checklist or the reviewer that measures it.
- `checklist_is_answer_form`: the self-assessment checklist is the form the judge fills in. Each item takes one verdict: `MET` with its
  evidence, `NOT MET` with what falls short, `N/A` with its why, or `NEEDS-MEASUREMENT`. The last heading asks what is wrong that no
  item covers. `make self-assessment-check` refuses an incomplete copy and never judges a verdict.
- `measurer_apart_from_assessor`: the `process-measurer` agent writes a run's figures and judges none; the `process-assessor` rules on
  those figures and measures nothing. An item they do not settle goes back to the measurer, and the run stays open.
- `author_first_assessor_blind`: whoever evaluates the decision fills in the checklist and commits it; `make
  self-assessment-bundle ROLE=assessor` is refused until then. The assessor then judges every item without those answers, and a
  difference is a finding. A first copy changed after the assessor's bundle was written closes no run. Instead: start another run
  on a later day.
- `assessor_tested_by_seeded_flaw`: `make self-assessment-seed` plants one wrong figure in a copy of a run, to see whether the
  assessor finds it. The assessor is not told. It is run by hand and says nothing of the decision. Its close records `FOUND`,
  `MISSED` or `NEEDS-MEASUREMENT` in `docs/process/seeded-flaws.jsonl`, sends nothing back to the measurer, and is refused in a
  copy of the repository without the seed's key. Instead: close it in the copy that seeded it.

No rule here has an escape.
