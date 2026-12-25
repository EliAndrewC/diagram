An optimization that is never looked at again stands forever, whether or not it still pays. The register makes each one say, on the
day it is added, what it was measured to save and what figure would show it is not worth its cost, so that it can be judged again on a
date. The check exists because the entry is easiest to write by whoever has just built the thing, and easiest to forget.

`guard_module`, `threshold_constant`, `chain_target`, `landing_step` and `agent_file` read paths and names, never prose
(`prose_by_hand`), and each doubtful form is left out: a check that fires on correct work teaches a session to escape every check, so
a miss is taken as cheaper than a false refusal.

## What is detected

- `guard_module`: a guard's own parts (`<name>_hooks/x.rs`) belong to the guard, so they owe nothing. The rule's directories are
  `rust/guard/src/guards/` and `rust/guard/shared/src/guards/`. The code reads further than the rule, by `MODULE_DIRS` in
  `rust/guard/shared/paths/src/guard_files.rs`: every `guards/` directory under `rust/guard/` that a guard's module may stand in, and
  two where guards stood before, so that an older commit still names its guard. No source says why only the two suffixes,
  `_hooks.rs` and `_gate.rs`, count.
- `threshold_constant`: the crates are `rust/guard/`, `rust/gate/`, `rust/browser/` and `rust/embed/`, whose numbers cost a session time
  or tokens. The engine's are drawing rules, listed by `make tunables`. Test files are not read, and only a line that
  starts at column 0 is, so a constant inside a function, an `impl` or an inline test module passes. No source gives a reason for
  either boundary. The name needs a threshold's word, `CAP`, `MAX`, `BUDGET`, `_S` and `_DAYS` among them (the whole list is
  `THRESHOLD_WORDS` in `rust/gate/crates/checks/src/checks/audit_register/detect.rs`); a unit's name alone, such as `GB`, is a
  conversion and passes.
  A new threshold is missed where its name already stands elsewhere in those crates, the price of `delta_alone`'s reading by name.
- `chain_target`: the chain is what every landing or builder's close runs: `done`, `quick`, `static`, `hooks-test`, `closing-checks`,
  `land`, `land-batch` and `land-tooling`, and whatever they reach through prerequisites and `$(MAKE)` calls, to any depth. An old
  target newly wired in counts, since it is from then on that landings pay for it.
- `landing_step`: a landing refusal has no name, so refusals are counted, and one more is one to cover. A script counts where a
  landing recipe (`make land`'s, `land-batch`'s or `land-tooling`'s), a Makefile variable one expands, or the push's own
  `scripts/land-tooling.sh` and `scripts/sync-with-main.sh` name it. The code reads further than the rule: it also takes
  what a called script names in its turn, to any depth. Only shell scripts are read.
  A script named through a variable no plain loop binds is missed, and one a message only mentions is
  taken as called; both are accepted. `make land`'s phases are read from every file of the landing's crates by the quoted name their
  call gives, so one named through a constant or a variable is missed; none was on 2026-12-24.
- `agent_file`: an agent file is how a review or check that is an agent's comes into force. No source says why a skill or a saved
  workflow is not read beside it.
- `prose_by_hand`: a standing order in a document costs time as a guard does, but no path or name tells it from any other sentence. It
  is refused by nothing and has no escape to need.

## What an entry holds

`entry_whole` asks for eleven fields: `kind`, `title`, `for`, `measured`, `measurement`, `command`, `falsifier`, `threshold`, `cost`,
`last-audited` and `cadence-days`. Every entry is read at each run. Work is refused for one it changes, and for one whose `covers:` line
names what it adds, because a stub would otherwise silence the check. Any other's fault is told in a line of its own, by a filing's
reply too, so that whoever reads it can mend the entry: one bad entry once refused every filing by others. `measured: unmeasured` passes only with `first-audit:`, the measurement that will be its first. A threshold or a cadence no
record states is labeled a GUESS in its entry.

`entry_whole` takes two kinds: `adopted`, or `declined` for an option weighed and not built, whose falsifier says what would reopen
it. That a declined option is recorded at all is `DECISION_RECORDED_WHERE_MADE`'s rule, as is the refusal of a saved measurement no entry names,
which the same check prints; its escape opens both.

## Where it is asked

- `asked_at_landing`: a builder's checks and the hand-in run only what needs a builder's answer at once, and this waits for the landing,
  where work leaves `develop`. `make builder-checks BUILDER_AUDIT_REGISTER=1` asks it early. The cost is that a missing entry can stop
  a whole batch. Work tagged as blocking all other work goes straight to main, past the landing, so the lane asks it of exactly what
  main would take, just before that push. Work refused there is not sent back: it waits for the batch, where the landing asks again.
- `filing_asked`: a session's filing passes no builder and no review, so what it adds unnamed would stop a batch none of whose work was at
  fault. A filing under `specs/` alone is not asked: nothing there is a mechanism or an entry. Where the
  filing also moves `develop`, one that touches an entry or a saved measurement is asked again, since an entry may stand on `staging`
  alone. One that adds a mechanism and touches neither is asked at `staging` only; no source explains why.
- `delta_alone`: the base is the one the landing or filing names, else where the work left `develop`. Without that, work would be
  refused for what other work waiting beside it adds. No escape is needed: what it leaves out is never refused.
- `adder_named_last`: of a refusal longer than four lines the landing shows the first three and the last, each cut to 240 characters (both
  numbers a GUESS, `OWN_FIRST` and `OWN_LINE` in `rust/gate/crates/cohort/src/push.rs`), and the lane finds the change to blame by a path
  in them. So up to four findings are shown; of more, the rest are counted, and come at the next landing or by running the check. A
  refusal naming no file stops the lane instead of returning the work. The rule stops nothing, so it has no escape. Of a landing script
  the refusal names the script's own path and not its caller; no source says why. The limit: a change that only adds the call to an
  existing script is not found by the path the refusal prints.
- `overdue_listed`: an entry never audited comes before every dated one. Being overdue refuses nothing: the list is for whoever next
  audits, and the thing overdue is still in force.
