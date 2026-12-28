# The trial's notes, counted per list and question: count.py <repository root> [<list> prints each of its notes whole]
import glob, re, sys, collections
root = sys.argv[1]
want = sys.argv[2] if len(sys.argv) > 2 else None
HEAD = re.compile(r"^#{2,4} (\S+) Questions: ([A-Za-z -]+?)(?:, (.*?))? \(docs/")
Q = re.compile(r"^(\d+)\. \*\*(.*?)\*\*")
T = re.compile(r"\*\*Trial\*\*: (.*)")
rows, costs, tasks = [], [], collections.defaultdict(set)
for f in sorted(glob.glob(root + "/specs/**/*.md", recursive=True)):
    lst = sort = q = None
    state = "closed" if "/closed/" in f else "open"
    ans = ""
    for line in open(f, encoding="utf-8", errors="replace"):
        if m := HEAD.match(line):
            tid, lst, sort = m.group(1), m.group(2), m.group(3) or ""
            if "/features/" in f: tid = f.split("/")[-1][:-3]
            q = None
        elif line.startswith("#"):
            lst = None
        elif lst and (m := Q.match(line)):
            q, ans = int(m.group(1)), ""
        elif lst and q and "**Answer**:" in line:
            ans = line.split("**Answer**:")[1].strip()
        elif lst and q and (m := T.search(line)):
            n = m.group(1).strip()
            y = re.search(r"settled it: (yes|no)\b(?! or)", n)
            c = re.search(r"what was done: (yes|no)\b(?! or)", n)
            kind = "unfilled" if n.startswith("<") else "noted" if y and c else "other"
            rows.append((lst, q, tid, state, sort, kind, y and y.group(1), c and c.group(1), n, ans))
            tasks[lst].add((tid, state, kind))
        elif lst and "**What this list cost**:" in line:
            costs.append((lst, tid, state, sort, line.split("cost**:")[1].strip()))
if want:
    for r in rows:
        if r[0] == want and r[5] != "unfilled": print(f"{r[1]}\t{r[2]}\t{r[4]}\t{r[6]}/{r[7]}\t{r[8][:200] if r[5]=='other' else ''}\t{r[9][:400]}")
    for c in costs:
        if c[0] == want and not c[4].startswith("<"): print("COST", *c[1:], sep="\t")
    sys.exit()
print("list\ttasks noted\ttasks unfilled\tof them closed")
for l, s in sorted(tasks.items()):
    n = {t for t, _, k in s if k != "unfilled"}
    u = {t for t, _, k in s if k == "unfilled"} - n
    print(l, len(n), len(u), len({t for t, st, k in s if t in u and st == "closed"}), sep="\t")
print("\nlist\tquestion\tnoted\tyes/no\tyes/yes\tno/yes\tno/no\tother")
c = collections.defaultdict(collections.Counter)
for r in rows:
    if r[5] != "unfilled": c[r[0], r[1]][f"{r[6]}/{r[7]}" if r[5] == "noted" else "other"] += 1
for k, v in sorted(c.items()):
    print(*k, sum(v.values()), *(v[x] for x in ("yes/no", "yes/yes", "no/yes", "no/no", "other")), sep="\t")
