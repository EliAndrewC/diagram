# Of the refusals of a command choosing `--ours` or `--theirs`, those whose session had seen the file named in conflict just before: the
# transcript's 60 lines before the command name it beside git's words for one. It runs `kinds.py` first, whose counts it prints too.
# Run: python3 conflicts.py
import glob, json, os, re, sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kinds import kind, rows


def seen(e):
    c, t = e["command"], e["transcript"]
    key = json.dumps(c)[1:-1][:120]
    for p in [t] + glob.glob(t[:-6] + "/subagents/*.jsonl"):
        if not os.path.exists(p):
            continue
        lines = open(p, errors="replace").read().split("\n")
        at = next((i for i, l in enumerate(lines) if key in l), None)
        if at is None:
            continue
        before = "\n".join(lines[max(0, at - 60):at])
        words = re.search(r"--(?:ours|theirs)([^;&|\n]*)", c)[1].split()
        names = [os.path.basename(w.strip("\"'")) for w in words if "$" not in w]
        sign = r'(CONFLICT[^\n]{0,200}|\b(UU|AA|DU|UD|U) |[Uu]nmerged|conflict[^\n]{0,400})[^"]{0,300}'
        hit = any(n and n != "--" and re.search(sign + re.escape(n), before) for n in names)
        return "seen in conflict" if hit else "not seen"
    return "no transcript left"


sides = [e for e in rows.values() if e["rule"] == "would-discard-dirty" and kind(e["command"]) == "side"]
print(len(sides), dict(Counter(seen(e) for e in sides)))
