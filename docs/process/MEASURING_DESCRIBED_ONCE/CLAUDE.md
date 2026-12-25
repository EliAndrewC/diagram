How the project measures its own work is described in one document, and a check refuses a measurement it does not name

- `one_document`: what is counted, how it is captured, which report answers which question, what the figures are used for and where they are
  weak stand in `docs/process/measurement.md` and its parts, `docs/process/measurement/`. Any other file points there.
- `code_is_right`: where the document and the code differ, the document is mended. A fault found in the code is filed as a task.
- `bundles_name_it`: both bundles of a self-assessment run, the measurer's and the assessor's, name the document by its path.

**Refused** by `l7r-gate check measurement-doc`, with no escape; each refusal says the line to write:

- `report_named`: a measurement make target the document does not name as `make <target>`. A target is one where its recipe runs the gate's
  `measure` or a script of `scripts/measure/`, or where the check's own list, `NAMED`, finds it. Instead: give it a line in section 6.
- `module_named`: a source file directly in `src/measure/` of `rust/gate/crates/measure`, or of a crate split off it (the check's
  list, `MODULES`: `measure_lane`, `_sampler`, `_session`, `_time`, `_usage`, `_where`), whose path the document does not hold. Instead: name it in the
  reference table or in its report's line.
- `others_ruled_out`: any other make target with no line in `docs/records/measurement-ruled-out.jsonl` saying why it reports no figure.
  A target reports one where its help line says its purpose is a figure of the project's or the engine's work, not where it prints one
  beside its own. Instead: write that line, or, where it does report one, enter it in `NAMED` and in section 6.
- `lists_kept_true`: an entry of `NAMED` that finds no target; a ruled-out line that is malformed, repeated, without a reason, or for a
  target that is gone or is a measurement. Instead: drop or mend the entry.

What the check judges, and when:

- `measured_tree_only`: a tree without `rust/gate/crates/measure` is passed. Where that crate stands, a missing document is refused.
- `asked_late`: `make quick`, `make doc-checks`, `make static` and the push ask the check. A builder's checks and the hand-in do not.
