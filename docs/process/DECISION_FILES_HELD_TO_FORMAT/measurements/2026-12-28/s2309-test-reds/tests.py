# The tests make builder-checks refused between two times for naming no rule of a decision their code cites (python3 -I tests.py
# <repository> <since> <until>, UTC, 2026-12-28T02:44), read from the builders' transcripts: each test was there before the run
# (old) or not (new), by staging as it stood then, and which decisions' rules its Asserts lines name on staging at the time of the count.
import collections, datetime, glob, json, os, re, subprocess, sys

REPO, SINCE, UNTIL = sys.argv[1:4]
began = datetime.datetime.fromisoformat(SINCE + "+00:00").timestamp()
REFUSED = r"check-process-idents: (\S+): \d+ tests? of the code citing (\w+) names no rule of its card: (.*?) - "


def git(*args):
    return subprocess.run(["git", "-C", REPO, *args], capture_output=True, text=True).stdout


def comments_of(text, name):
    lines = text.split("\n")
    for i, line in enumerate(lines):
        if f"fn {name}(" in line:
            a, b = i, i + 1
            while a and lines[a - 1].strip().startswith(("//", "#[")):
                a -= 1
            while b < len(lines) and lines[b].strip() not in ("}", "#[test]"):
                b += 1
            return "\n".join(lines[a:b])
    return None


runs, seen = [], set()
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
            if b.get("type") == "tool_use" and b.get("name") == "Bash":
                if re.search(r"make\s[^\n|;]*(builder-checks|check process-idents)", b["input"].get("command", "")):
                    calls[b["id"]] = d.get("timestamp", "")
            elif b.get("type") == "tool_result" and b.get("tool_use_id") in calls:
                i = b["tool_use_id"]
                if i not in seen and SINCE <= calls[i] < UNTIL:
                    seen.add(i)
                    x = b.get("content") or ""
                    runs.append((f, calls[i], x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x)))
counts, of_run, pairs = collections.Counter(), collections.defaultdict(list), set()
refused = [r for r in runs if re.search(REFUSED, r[2])]
for f, t, x in sorted(refused, key=lambda r: r[1]):
    for file, ident, names in re.findall(REFUSED, x):
        first = (f, file, ident) not in pairs
        pairs.add((f, file, ident))
        now = git("show", f"staging:{file}")
        if not file.endswith(".rs") or not now:
            counts["file not read"] += first
            continue
        before = git("show", git("rev-list", "-1", f"--before={t[:19]}Z", "staging").strip() + ":" + file)
        for name in names.split(", "):
            said = comments_of(now, name)
            if said is None:
                kind = "gone"
            else:
                rules = set(re.findall(r"([A-Z]+(?:_[A-Z0-9]+)+)\.[a-z]", " ".join(re.findall(r"(?://|#) .*Asserts (.*)", said))))
                other = bool(rules - {ident})
                kind = ("both" if other else "its own") if ident in rules else ("another's alone" if other else "none")
            counts[("old, " if f"fn {name}(" in before else "new, ") + kind] += first
            of_run[f, t].append(kind)
print(f"{len(runs)} runs in {len({r[0] for r in runs})} sessions; {len(refused)} runs in {len({r[0] for r in refused})} sessions refused such a test")
for kind, n in counts.most_common():
    print(f"{n} {kind}")
alone = [all(k == "another's alone" for k in v) for v in of_run.values()]
either = [all(k in ("another's alone", "both") for k in v) for v in of_run.values()]
print(f"of {len(of_run)} runs read, every refused test names another's rule alone in {sum(alone)}, another's with or without its own in {sum(either)}")
