- The reviewer criteria declared in every `ident.json`, the agents they name, the bundle writers that ask for criteria, and the
  `criteria.md` files that point into an agent's own file. The commands are in a run's commands.txt.
- The bounds: a bundle writer is counted by its call of `for_agent`, so one that read `criteria.md` another way would be missed. Whether an
  agent's own file asks the criterion's question well is not measured.
