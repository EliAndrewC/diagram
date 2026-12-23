# `decision_quiz/` - `make decision-quiz IDENT=`

Tests whether a process decision's directory conveys the decision: one agent writes questions, others answer them from the directory
alone, a grader scores them. `../decision_quiz.rs` is the command, each run of it one step; its opening comment lists the steps.

| open | when |
|---|---|
| `bundles.rs` | what each agent is given to read, and what is kept from it |
| `form.rs` | the form of the questions, answers and grades, and the share of scenario questions |
| `intake.rs` | the writer's questions taken in or refused |
| `blind.rs` | a draft refused because its writer saw the decision's own directory |
| `trace.rs` | which tasks the writer is given as the decision's source |
| `runs.rs` | who reads in a run (`READERS=`), and when a run is owed |
| `record.rs` | a run's tokens and scores (`AGENTS=`) |
| `parts.rs` | a stored file cut to the size bar and read back whole |

**Never point an agent's bundle at `docs/process/<IDENT>/`**: reading any file there attaches that decision's `CLAUDE.md` to the agent, which
gives it the answers. A bundle holds a copy.
