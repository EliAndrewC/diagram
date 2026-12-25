# Is the question whether a task is a speed-up worth asking: of the tasks a filing was refused for with it, how many were then filed as
# one? Reads `make guard-log GUARD=task-add SINCE=<day> FULL=1` on its input. A task is known by its title without its tags. One whose type
# or `SPEEDUP=no` was given before anyone asked is counted apart, as is one asked and never filed under that title.
import re
import sys

rows, rule = {}, None
for line in sys.stdin:
    if m := re.search(r"/speed-up:(asked|no|program|yes)\b", line):
        rule = m[1]
    elif rule and (m := re.match(r"\s+command: (.*)", line)):
        rows.setdefault(m[1], set()).add(rule)
        rule = None
asked = [r for r in rows.values() if "asked" in r]
yes = sum("yes" in r for r in asked)
no = sum("no" in r and "yes" not in r for r in asked)
print(f"asked\t{len(asked)}")
print(f"of them filed as a speed-up\t{yes}")
print(f"of them answered no\t{no}")
print(f"of them not filed under that title\t{len(asked) - yes - no}")
print(f"never asked, a filer's no given beforehand\t{sum(r == {'no'} for r in rows.values())}")
print(f"never asked, a close-out's own no\t{sum('program' in r for r in rows.values())}")
print(f"never asked, the type given beforehand\t{sum('asked' not in r and 'yes' in r for r in rows.values())}")
