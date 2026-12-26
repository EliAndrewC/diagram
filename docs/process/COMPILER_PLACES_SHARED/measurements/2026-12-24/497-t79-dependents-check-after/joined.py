"""Read-only: steps.py's five-or-more-crate steps split by whether a call of the step named more than one crate.

joined.py <steps.py> <git common dir> <from> <to>: runs steps.py itself, so a step is cut as it cuts one."""
import sys

path, sys.argv = sys.argv[1], sys.argv[1:]
source = open(path).read().replace("t0=g[0][3][\"t0\"],", "t0=g[0][3][\"t0\"], joined=any(len(c[3][\"crates\"]) > 1 for c in g),")
exec(compile(source, path, "exec"))
some = [s for s in steps if s["n"] >= 5]
total("5 and over", some)
total("a joined call", [s for s in some if s["joined"]])
total("none joined", [s for s in some if not s["joined"]])
nothing = [s for s in some if not s["joined"] and not s["units"]]
total("none, 0 units", nothing)
