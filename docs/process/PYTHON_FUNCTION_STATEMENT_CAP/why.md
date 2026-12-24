The project had settled on a mechanical cap on function length in place of a standing call to break functions up for readability, and
only the cap on a file's length had been built. This decision was the missing half: a number a check holds, not a sentence asking for
judgment.

`statements_capped` counts statements because a long literal or a wrapped string makes a function long in lines and no harder to follow.
Ruff's count was taken because the lint already ran it and it gives the same answer every time. The 100 is the GM's ruling, made on a
survey of 1,209 public repositories (measured 2026-10-10): 131 set it, the second most common value and the most common chosen over the
default of 50. A nested function does not help because ruff counts its statements in its parent too. The five trees are the project's own
working code, three of them outside the rest of the lint for the sake of their formatting alone; `specs/` and the old hand-drawn pool were
left out as records written once, where the cap could be met only by editing history. The push asked it as well as the gate because
a push of `tests/` or `scripts/` alone ran no gate. It ran first in `make static` and `make quick` so that a session read its message, with
both ways out, and not ruff's bare one.

`suppression_reasoned` closes the ways to silence the cap without answering it: each form it refuses either names no rule, gives no reason
or exempts more than one function. The reason sits on the `def` line because it speaks for that one body. No source explains why three words
is the least a reason may have.

`root_config_pinned` stands because three of the trees are on the lint's excluded list, and a settings file nearer the code would
otherwise win over the root's.

Its limits today: no code holds any of the three, and none of the five trees holds a Python file. The Python scripts kept with
measurements under `docs/` and `specs/` were never in its reach. A Rust function has a cap of its own, 100 lines and not statements, set
out in `docs/guidance/engine/rust-code.md`, "Functions"; no process decision owns that one yet.
