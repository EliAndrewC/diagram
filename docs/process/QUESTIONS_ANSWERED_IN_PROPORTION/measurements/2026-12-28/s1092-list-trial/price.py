# What each question's answers are in bytes, over every list answered, noted or not: price.py <repository root>
import collections, glob, re, statistics, sys
by, places = collections.defaultdict(list), collections.Counter()
for f in glob.glob(sys.argv[1] + "/specs/**/*.md", recursive=True):
    t = open(f, encoding="utf-8", errors="replace").read()
    for m in re.finditer(r"^#{2,4} \S+ Questions: ([A-Za-z -]+?)(?:, [^(]*)? \(docs/.*?(?=^#|\Z)", t, re.M | re.S):
        for q in re.split(r"^(?=\d+\. \*\*)", m.group(0), flags=re.M)[1:]:
            a = re.search(r"\*\*Answer\*\*: ([^\n]*)(?:\n   - \*\*After the work\*\*: ([^\n]*))?", q)
            if a and not a.group(1).startswith("<"):
                by[m.group(1), int(q.split(".")[0])].append(len(a.group(1)) + len(a.group(2) or ""))
            if "**Trial**: <" in q: places["closed" if "/closed/" in f else "open"] += 1
print("trial notes still empty\t", dict(places))
print("list\tquestion\tanswers\tmedian bytes\tbytes in all")
for k, v in sorted(by.items()): print(*k, len(v), round(statistics.median(v)), sum(v), sep="\t")
