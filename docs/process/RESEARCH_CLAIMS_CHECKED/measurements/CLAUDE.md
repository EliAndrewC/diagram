- `make guard-log GUARD=claims-gate FULL=1` holds the gate's refusals and, since the escape is logged there too, its escapes; it names
  no task, so a share of landed tasks is bounded from above by taking each firing as a task of its own.
- The bypass records (`<git common dir>/l7r-records/bypass-log/<month>/`) hold one file an escaped push, its reason in `why`.
- `make claims-report` prints, in its first line, the claims in scope by verdict and how many are owed.
