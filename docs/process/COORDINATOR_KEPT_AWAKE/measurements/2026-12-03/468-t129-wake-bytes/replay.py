import json, sys
from datetime import datetime, timezone
MOVES = {"batch","run","beside","fixup","fixed","taken","landed","eject","revert","carry","snapshot","move","push","take-main"}
STALL = 45*60
def t(u): return datetime.fromisoformat(u).timestamp()
log = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
lo, hi = sys.argv[2], sys.argv[3]
def info(i, l):
    line = l["line"]
    if l.get("why") == "heartbeat":
        now = t(l["utc"])
        return any(o.get("event") in MOVES and "tier" not in o and 0 <= now - t(o["utc"]) < STALL for o in log[:i])
    # a landed line in the landed line's own form, a filings fast-forward
    return (" landed - " in line and line.startswith("lane: batch ")) or "fast-forwarded main to develop" in line
shown = [(i, l) for i, l in enumerate(log) if l.get("event") == "owed" and lo <= l["utc"] < hi
         and not l.get("moved") and not l.get("shown")]
# before: each distinct second's lines a wake, each line printed whole
b_wakes = len({l["utc"] for _, l in shown}); b_bytes = sum(len(l["line"].encode()) + 1 for _, l in shown)
# after: info lines wake nothing; they ride, less 'lane: ', in one summary line ahead of the next owing line
a_wakes = 0; a_bytes = 0; pending = []; carried = 0
for u in sorted({l["utc"] for _, l in shown}):
    group = [(i, l) for i, l in shown if l["utc"] == u]
    for i, l in group:
        if info(i, l): pending.append(l["line"])
    owing = [l["line"] for i, l in group if not info(i, l)]
    if owing:
        a_wakes += 1
        if pending:
            a_bytes += len(("lane: meanwhile, owing nothing: " + "; ".join(p[len("lane: "):] for p in pending)).encode()) + 1
            pending = []
        a_bytes += sum(len(o.encode()) + 1 for o in owing)
carried = sum(len(p[len("lane: "):].encode()) + 2 for p in pending)
print(f"{lo}..{hi}: lines {len(shown)}; wakes {b_wakes} -> {a_wakes}; bytes in wakes {b_bytes} -> {a_bytes}; "
      f"info lines past the window's last wake: {len(pending)} ({carried} bytes, shown later in a summary or whole at a prompt)")
