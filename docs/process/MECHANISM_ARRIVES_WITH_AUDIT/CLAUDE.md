A mechanism that costs time or tokens lands with an audit entry: why it exists, its measurement and its falsifier

An entry is `docs/process/audits/<slug>.md`; its `covers:` lines name the mechanisms it answers for.

**Refused where no `covers:` line names it.** Instead: write the entry, whose fields the refusal prints, or add the line to the entry
the thing belongs to.

- `guard_module`: a new guard, `<name>_hooks.rs` or `<name>_gate.rs` in a guard crate's `guards/`.
- `threshold_constant`: a new module-level integer, float or `Duration` in the tooling's crates whose name reads as a cap,
  wait, count or budget.
- `chain_target`: a make target newly reached from the gate and landing chain.
- `landing_step`: a new push check, `make land` phase, landing gate or landing refusal, or a script newly called from a
  landing recipe or the push's own scripts.
- `agent_file`: a new `.claude/agents/<name>.md`.

**Refused in an entry the work changes, or one covering what it adds:**

- `entry_whole`: a field missing, or a date, kind or cadence that does not read. Instead: mend the line named. Any other entry's fault is
  told and refuses nothing.

**Escape** for all six: `AUDIT_ENTRY_OK="<reason>"` before `make static`, `make file-staged` or your own landing or push, two words and
eight characters or more (`GUARD_ESCAPE_STATES_REASON.reason_floor`: a ruling, not a measured value; a shorter reason does not open the
check), for a thing the check misreads as a mechanism; recorded in the guard log. It does not travel with a hand-in: where the lane lands
the work, name the misread thing in an entry's `covers:` line. It opens `entry_whole` too but is meant for no case there: mend the entry.

- `delta_alone`: only what the work adds to its base is judged; a rename, or a constant or call moved, adds nothing.
- `asked_at_landing`: `make static` and the push ask it, and the lane's direct route to main before its push. A builder's checks and the
  hand-in do not.
- `filing_asked`: `make file-staged` asks it before `staging` moves, unless the filing stays under `specs/`. A refusal, which the
  escape above passes here too, does to the filing what `LANDING_TAKES_FINISHED_WORK.filing_holds_back` says.
- `adder_named_last`: a refusal opens with what it found and ends with the last of it, each with the file adding it, the entry to write
  between.
- `prose_by_hand`: a rule written in prose is not detected; its entry is written when the rule is, or when someone finds it missing.
- `overdue_listed`: `make audits` lists every entry, the longest overdue first, then the mechanisms no entry names.
