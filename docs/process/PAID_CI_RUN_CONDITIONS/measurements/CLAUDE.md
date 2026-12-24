- The lane keeps each landing's log under `<git common dir>/l7r-lane/attempts/`. A gated push prints `verdict: PUSH` or
  `verdict: REFUSE(<the first failure>)` there, each condition above it. The run counts the verdicts, and the conditions by outcome.
- Its limits: only the lane's own pushes are logged, and only the logs it still keeps; an undecided route prints no verdict.
