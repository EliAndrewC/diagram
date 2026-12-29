A decision's reviewer criterion stays in the decision's own files and is given to a shared agent in its bundle

A criterion here is an entry of kind `reviewer` in the `enforcement` of a decision's `ident.json`: a judgment that carries the decision
out and that the author cannot make of their own work. A `reviewer` entry of `self_assessment` is the assessor's, and is not held here.

- `criterion_kept_with_decision`: the entry's `what` is the heading of a `## ` section in the decision's own `criteria.md`, and its `agent`
  is the agent that applies it. `karo-gate check process-idents`, in `make quick` and at the push, refuses an entry with no `agent` and
  one whose criterion the file lacks. Instead: name the agent, or write the section under that heading.
- `no_agent_for_one_criterion`: the agent is one that exists. The same check refuses a name with no file `.claude/agents/<agent>.md`.
  Instead: name the shared agent whose work the criterion belongs to. A new agent is made only where the verdicts, the reading or
  the tools differ from every existing one's, which is judged by hand.
- `shared_agent_fed_criteria`: the criterion reaches its agent in the bundle of the work it judges, never in the agent's own file. A bundle
  carries, for each decision the change cites, the sections whose entries name that agent and no others, as they stand at the last
  change citing it. Today the lane's tier review does this, for `spec-fidelity`; a plan review's bundle carries one criterion,
  `PROCESS_CHANGE_NAMES_ITS_RULE`'s; `why.md` says what that leaves out. No check
  refuses a criterion whose agent's bundle does not carry it. Instead, for such an agent: `criteria.md` points to the place in the agent's
  own file that asks its question, until the bundle carries it.

No rule has an escape.
