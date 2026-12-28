# The tasks filed with a lighter way (a small change to a hook, a quick count): light.py <repository root>
import glob, re, sys
print("task\tstate\tlist\tasked\tanswered\tadded\tbytes of answers\tsaid small change")
for f in sorted(glob.glob(sys.argv[1] + "/specs/**/*.md", recursive=True)):
    t = open(f, encoding="utf-8", errors="replace").read()
    for m in re.finditer(r"^#+ (\S+) Questions: ((Hook, small change|Measurement, quick count)[^(]*)\(.*?(?=^#|\Z)", t, re.M | re.S):
        b = m.group(0)
        asked = re.search(r"Asked: ([\d, ]+)", b)
        asked = [int(x) for x in re.findall(r"\d+", asked.group(1))] if asked else []
        got = {int(q): a for q, a in re.findall(r"^(\d+)\. \*\*.*?- \*\*Answer\*\*: ([^\n]*)", b, re.M | re.S) if not a.startswith("<")}
        print(m.group(1) if "/features/" not in f else f.split("/")[-1][:-3], "closed" if "/closed/" in f else "open", m.group(2).strip(), asked, sorted(got),
              sorted(set(got) - set(asked)), sum(map(len, got.values())), "yes" if "**Small change.**" in t else "no", sep="\t")
