- `scripts/gates/l7r-gate.sh check audit-register --range <base> <head> --root "$PWD" --empty-register` names what a landing added; run
  again without `--empty-register`, it refuses what the register at that head does not name. Read each detection: one that adds no cost
  in time or tokens is a false fire. Give a base from after the landing's files last moved between crates, or their phases and refusals
  read as new.
- `make guard-log GUARD=audit-register FULL=1` counts refusals and escapes. A refusal's line does not say what was refused, so false fires
  are counted from the replay alone.
