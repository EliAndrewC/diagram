- `make guard-log GUARD=builder-pool FULL=1`: each firing of the rules `container-killed` (a target of 1 or -1) and
  `keep-alive-killed` (process 1 or its sleep reached; before S1175 it logged under the first), with its command. The run counts them
  and how many could not have reached process 1.
- Its limits: the log shows a refused command, never one the guard failed to refuse.
