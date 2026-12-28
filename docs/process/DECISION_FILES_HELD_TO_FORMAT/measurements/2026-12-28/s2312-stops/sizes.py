# The builder-checks runs that stopped before compiling for a Markdown file over its size, by which files stopped them: a decision's
# history.md alone, with others, or others alone (python3 -I sizes.py <since> <until>, UTC), read from the builders' transcripts.
import collections, datetime, glob, json, os, re, sys

SINCE, UNTIL = sys.argv[1:3]
began = datetime.datetime.fromisoformat(SINCE + "+00:00").timestamp()
runs, sessions, seen, refused = collections.Counter(), collections.defaultdict(set), set(), collections.Counter()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(f) < began:
        continue
    calls = {}
    for line in open(f, errors="replace"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        content = (d.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if b.get("type") == "tool_use" and b["name"] == "Bash":
                calls[b["id"]] = b["input"].get("command", "")
            if b.get("type") != "tool_result" or b["tool_use_id"] in seen or b["tool_use_id"] not in calls:
                continue
            if not SINCE <= d.get("timestamp", "") < UNTIL:
                continue
            seen.add(b["tool_use_id"])
            x = b.get("content") or ""
            x = x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x)
            files = set(re.findall(r"^md-size: (\S+) (?:is [\d,]+ bytes|was moved)", x, re.M))
            if not files or "stopped before compiling" not in x or "builder-checks" not in calls[b["tool_use_id"]]:
                continue
            old = {n for n in files if re.fullmatch(r"docs/process/\w+/history\.md", n)}
            kind = "history alone" if old == files else "history and others" if old else "others alone"
            runs[kind] += 1
            sessions[kind].add(f)
            refused.update(files)
print({k: f"{n} runs in {len(sessions[k])} sessions" for k, n in runs.items()})
print(refused.most_common(12))
