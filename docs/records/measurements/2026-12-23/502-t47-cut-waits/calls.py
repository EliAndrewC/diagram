"""Every builder Bash call that asks a slow check, from the session transcripts: start, seconds, tree, goal, how it ended.

    python3 calls.py <from UTC> <to UTC> <out.jsonl>
"""
import glob, json, os, re, sys
from datetime import datetime
def at(t): return datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
lo, hi = at(sys.argv[1]), at(sys.argv[2])
ROOT = os.path.expanduser("~/.claude/projects/")
GOAL = re.compile(r"\bmake\b[^|;&\n]*?\b(builder-checks|crate-checks|rust-test|builder-done|decide|plan-delta|process-refs)\b")
out, nfiles = [], 0
for path in glob.glob(ROOT + "-diagram*/**/*.jsonl", recursive=True):
    try:
        if os.path.getmtime(path) < lo: continue
        fh = open(path, errors="replace")
    except FileNotFoundError: continue  # swept while this ran
    nfiles += 1
    open_ = {}
    with fh:
        for line in fh:
            if '"tool_use' not in line and '"tool_result' not in line: continue
            if not any(g in line for g in ("builder-checks", "crate-checks", "rust-test", "builder-done", "decide", "plan-delta", "process-refs")) and not any(i in line for i in open_): continue
            try: d = json.loads(line)
            except ValueError: continue
            if "timestamp" not in d: continue
            c = (d.get("message") or {}).get("content")
            if not isinstance(c, list): continue
            for b in c:
                if not isinstance(b, dict): continue
                if b.get("type") == "tool_use" and b.get("name") == "Bash":
                    cmd = b["input"].get("command", "")
                    m = GOAL.search(cmd)
                    if m: open_[b["id"]] = (d["timestamp"], m.group(1), cmd, d.get("cwd"), b["input"].get("run_in_background"))
                elif b.get("type") == "tool_result" and b.get("tool_use_id") in open_:
                    t0, goal, cmd, cwd, bg = open_.pop(b["tool_use_id"])
                    if not lo <= at(t0) <= hi: continue
                    text = b.get("content")
                    if isinstance(text, list): text = "\n".join(x.get("text", "") for x in text if isinstance(x, dict))
                    out.append(dict(t0=t0, s=round(at(d["timestamp"]) - at(t0), 1), goal=goal, cwd=cwd, bg=bg, cmd=cmd, text=text or "", err=b.get("is_error"), path=path[len(ROOT):]))
seen, rows = set(), []
for r in sorted(out, key=lambda r: r["t0"]):
    k = (r["t0"], r["cmd"])
    if k not in seen: seen.add(k); rows.append(r)
with open(sys.argv[3], "w") as fh:
    for r in rows: fh.write(json.dumps(r) + "\n")
print(nfiles, "files,", len(rows), "calls")
