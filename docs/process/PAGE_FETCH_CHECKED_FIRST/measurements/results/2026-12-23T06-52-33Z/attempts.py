# Usage: python3 -I attempts.py <source-attempts.jsonl> <since YYYY-MM-DD>. By route: attempts, of a page tried before, of a page closed before.
import collections, json, sys

path, since = sys.argv[1], sys.argv[2]
outcomes = collections.defaultdict(set)
n, before, closed = collections.Counter(), collections.Counter(), collections.Counter()
blocked = 0
for line in open(path, encoding="utf-8"):
    x = json.loads(line)
    url, route = x["url"], x.get("route") or "(none)"
    host = url.split("/")[0].lower()
    blocked += host == "grokipedia.com" or host.endswith(".grokipedia.com")
    if x["date"] >= since:
        n[route] += 1
        before[route] += url in outcomes
        closed[route] += bool(outcomes[url] & {"not-found", "not-applicable"}) if url in outcomes else 0
    outcomes[url].add(x["outcome"])
print(f"since {since}; lines on the blocked domain, whole log: {blocked}")
print("route\tattempts\ttried before\tclosed before")
for route, c in n.most_common():
    print(f"{route}\t{c}\t{before[route]}\t{closed[route]}")
