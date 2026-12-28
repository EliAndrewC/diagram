# What writing the lists cost, read from the transcripts: cost.py <repository root> <file listing the transcripts> ; for the tasks of the Hook and Measurement
# trial. A call belongs to a list where what it writes holds the opening 50 characters of one of the list's answers. Of a reply that writes
# more than the answers, the list is given the share of the reply's written characters that its answers and notes are.
import collections, glob, importlib.util, json, re, sys
from datetime import datetime
root = sys.argv[1]
HEAD = re.compile(r"^#{2,4} (\S+) Questions: ([A-Za-z -]+?)(?:, .*?)? \(docs/")
key = {}
for f in glob.glob(root + "/specs/**/*.md", recursive=True):
    t = open(f, encoding="utf-8", errors="replace").read()
    if "changed what was done: " not in t or "Trial**: cheap" not in t: continue
    if not re.search(r"Questions: (Hook|Measurement)", t): continue
    lst = None
    for line in t.splitlines():
        if m := HEAD.match(line):
            lst, tid = m.group(2), f.split("/")[-1][:-3]
        elif line.startswith("#"): lst = None
        elif lst and "**Answer**: " in line and "<one or" not in line:
            key[line.split("**Answer**: ")[1][:50]] = (tid, lst)
ts = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00"))
def strings(x):
    if isinstance(x, str): yield x
    elif isinstance(x, dict):
        for k, v in x.items():
            if k != "old_string": yield from strings(v)
    elif isinstance(x, list):
        for v in x: yield from strings(v)
res = collections.defaultdict(lambda: [0, 0.0, 0.0, 0, 0.0])
seen = set()
for f in open(sys.argv[2], encoding="utf-8").read().split():
    msgs, prev = {}, None
    for line in open(f, encoding="utf-8", errors="replace"):
        try: r = json.loads(line)
        except ValueError: continue
        if r.get("type") == "user": prev = r.get("timestamp")
        if r.get("type") != "assistant" or "message" not in r: continue
        m = r["message"]; i = m.get("id")
        e = msgs.setdefault(i, {"start": prev, "out": 0, "txt": "", "end": None, "ctx": 0})
        u = m.get("usage") or {}
        e["out"] = max(e["out"], u.get("output_tokens", 0)); e["end"] = r.get("timestamp")
        e["ctx"] = u.get("input_tokens", 0) + u.get("cache_read_input_tokens", 0) + u.get("cache_creation_input_tokens", 0)
        for c in m.get("content") or []:
            if isinstance(c, dict) and c.get("type") == "tool_use": e["txt"] += "\n".join(strings(c.get("input"))) + "\n"
    for i, e in msgs.items():
        if i in seen or "**Answer**" not in e["txt"] and not any(k in e["txt"] for k in key): continue
        seen.add(i)
        by = collections.Counter()
        for line in e["txt"].replace("\\n", "\n").splitlines():
            for k, v in key.items():
                if k in line: by[v] += len(line); break
        for v, n in by.items():
            share = min(1.0, n / max(1, len(e["txt"])))
            a = res[v]; a[0] += 1; a[1] += e["out"] * share; a[3] += e["out"]; a[4] += e["ctx"]
            if e["start"] and e["end"]: a[2] += (ts(e["end"]) - ts(e["start"])).total_seconds() * share
print("task\tlist\treplies\toutput tokens, list's share\tminutes, list's share\toutput tokens, whole replies\tcontext read by them")
for (t, l), a in sorted(res.items(), key=lambda x: (x[0][1], x[0][0])):
    print(t, l, a[0], round(a[1]), round(a[2] / 60, 1), a[3], round(a[4]), sep="\t")
