"""Why a cut check asked again in the same words got another run: what the session did between the two calls. Reads restarts.json.

    python3 why.py
"""
import collections, json, os, re
ROOT = os.path.expanduser("~/.claude/projects/")
R = [r for r in json.load(open("restarts.json")) if r[9] == "same words"]
WRITES = re.compile(r"sed -i|perl -\S*i|<<|git (checkout|merge|add|apply|stash|restore|reset)|(?<![0-9&])>{1,2} ?(?!/tmp|/dev|&)\S|\bmv |\bcp |\brm |task-add|decide|builder-done|rust-fmt|lint-fix|plan-delta|python3 (?!-c)")
by = collections.defaultdict(list)
for r in R: by[r[2]].append(r)
out = collections.Counter(); left = []; waits = collections.Counter()
for path, rs in by.items():
    acts, texts = [], []
    with open(ROOT + path, errors="replace") as fh:
        for line in fh:
            if '"tool_use"' not in line and '"tool_result"' not in line: continue
            d = json.loads(line)
            if "timestamp" not in d: continue
            c = (d.get("message") or {}).get("content")
            if not isinstance(c, list): continue
            for b in c:
                if isinstance(b, dict) and b.get("type") == "tool_use":
                    i = b["input"]; acts.append((d["timestamp"], b["name"], i.get("file_path") or i.get("command", "")))
                elif isinstance(b, dict) and b.get("type") == "tool_result":
                    x = b.get("content"); x = x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x or [] if isinstance(y, dict))
                    texts.append((d["timestamp"], x))
    for r in rs:
        a, b = r[0], r[6]
        mid = [x for x in acts if a <= x[0] <= b]
        after = next((t for t in texts if t[0] > b and "goes on" in t[1] and str(r[7]) in t[1]), ("", ""))[1]
        if any(n in ("Edit", "Write") for _, n, _ in mid): why = "a file edited between"
        elif any(n == "Bash" and WRITES.search(c.replace("2>&1", "")) for _, n, c in mid): why = "a command between may have written"
        elif "asked once more" in after: why = "the first run ended green and was asked once more"
        elif re.search(r"unchanged on .* - its last green", after): why = "no write seen; the new run stood on greens the first had kept"
        else: why = "no write seen, not explained"; left.append((r, mid, after[-700:]))
        out[why] += 1
        if r[4] is not None: waits[why] += 1
for k, n in out.most_common(): print(n, "| of them cut while waiting:", waits[k], "|", k)
json.dump(left, open("left.json", "w"))
