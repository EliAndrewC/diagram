"""The rows dry_run.py wrote, grouped: counts and the first example of each cause alone.

report.py <rows.jsonl> [<a later run's rows> ...]: a decision in two files is read from the later one."""
import collections
import json
import re
import sys

rows = [json.loads(line) for name in sys.argv[1:] for line in open(name)]
head = rows[0]
last = next((r for r in reversed(rows) if "together" in r), None)
probe = next((r["kinds"] for r in reversed(rows) if "kinds" in r), [])
kept = {r["ident"]: r for r in rows if "ident" in r}
failed = [r for r in kept.values() if "error" in r]
done = [r for _, r in sorted(kept.items()) if "error" not in r]


def cut(text, n=230):
    text = re.sub(r"\s+", " ", str(text))
    return text if len(text) <= n else text[:n] + "..."


def cause(title, hits):
    """`hits`: (ident, example) pairs, printed as the idents met, how often, and the first example."""
    idents = sorted({i for i, _ in hits})
    print(f"\n{title}: {len(idents)} decision(s), {len(hits)} time(s)")
    if hits:
        print(f"  first: {hits[0][0]}: {cut(hits[0][1])}")
        print("  " + ", ".join(idents[:8]) + (f" and {len(idents) - 8} more" if len(idents) > 8 else ""))


def counted(title, pairs):
    print(f"{title}: " + (", ".join(f"{k} {n}" for k, n in collections.Counter(pairs).most_common(12)) or "none"))


def kind(path):
    base = path.rsplit("/", 1)[-1]
    return base.rsplit(".", 1)[1] if "." in base else base


print(f"source {head['source'][:10]}; {head['decisions']} old-layout decisions, {head['asked']} asked, {len(done)} converted, {len(failed)} failed")
for r in failed[:3]:
    print("  failed:", r["ident"], cut(r["error"], 400))
print(f"seconds a decision, sum {sum(r['seconds'] for r in done):.0f}")
counted("cited sites by kind and form", [f"{k} {how}" for r in done for _, k, how in r["sites"]])
counted("files the ident.json names with no citation yet, by kind", [k for r in done for _, k in r["fresh"]])
print(f"decisions with no citation at all: {sum(not r['sites'] for r in done)}; tests of the citing code: {sum(n for r in done for _, n in r['tests'])}"
      f" in {sum(len(r['tests']) for r in done)} file(s) of {sum(bool(r['tests']) for r in done)} decision(s)")

for field, title in (("scope", "SCOPE, a line above each citation"), ("in_place", "SCOPE, the citation edited where it stands")):
    found = collections.defaultdict(list)
    for r in done:
        for line in r[field]:
            path = line.split(" ")[0]
            why = "more than comment lines" if "changes more than" in line else "outside the scope" if "is outside" in line else "other"
            found[(why, kind(path))].append((r["ident"], line))
    print(f"\n{title}: {sum(map(len, found.values()))} refusal(s)")
    for (why, k), hits in sorted(found.items(), key=lambda x: -len(x[1])):
        cause(f"- {why}, .{k}", hits)

found = collections.defaultdict(list)
for r in done:
    for path in r["light"]:
        found[kind(path) if not path.startswith("?") else "?"].append((r["ident"], path))
print(f"\nLIGHT HAND-IN, files read as code: {sum(map(len, found.values()))}")
for k, hits in sorted(found.items(), key=lambda x: -len(x[1])):
    cause(f"- .{k}", hits)

for name in sorted({n for r in done for n in r["size"]}):
    cause(f"CHECK {name}", [(r["ident"], r["size"][name]) for r in done if name in r["size"]])
cause("REFS, make process-refs failed", [(r["ident"], r["refs"]) for r in done if r["refs"]])
cause("HISTORY GAPS, the command failed", [(r["ident"], r["gaps"]) for r in done if r["gaps"][0]])

start = {re.sub(r"\d+", "#", p) for p in head["at_start"]}
found = collections.defaultdict(list)
for r in done:
    for p in r["problems"]:
        if re.sub(r"\d+", "#", p) in start or " ident(s), " in p:
            continue
        said = re.sub(r"[\w./-]+/[\w./:-]+", "<path>", p.replace(r["ident"], "<IDENT>"))
        rule = re.findall(r"\(([a-z_]+)[,)]", said)
        found[rule[-1] if rule else " ".join(re.sub(r"`[^`]*`|\d+|[A-Z][A-Z0-9_]{4,}(\.\w+)?", "#", said).split()[1:12])].append((r["ident"], p))
print(f"\nPROCESS-IDENTS on the converted tree: {sum(map(len, found.values()))} problem(s)")
for rule, hits in sorted(found.items(), key=lambda x: -len(x[1])):
    cause(f"- {cut(rule, 90)}", hits)

real = [(r["ident"], u) for r in done for u in r["unread"]]
cause("UNREAD CITATIONS, in a file the check reads", [(i, f"{u[0]}: {u[3]}") for i, u in real if u[2]])
counted("  by kind", [u[1] for _, u in real if u[2]])
cause("UNREAD CITATIONS, in a file outside what it reads", [(i, f"{u[0]}: {u[3]}") for i, u in real if not u[2]])
code = [(r["ident"], x) for r in done for x in r["paths_left"]]


def quoted(hit):
    path, _, text = hit[1].split(":", 2)
    return not path.startswith("docs/") and not re.match(r"\s*(//|#|<!--)", text)


cause("PATH TO decision.md LEFT, in code (the scope refuses its edit)", [h for h in code if quoted(h)])
cause("PATH TO decision.md LEFT, in a comment or a document", [h for h in code if not quoted(h)])
cause("  that path pointed at why.md, refused by the scope", [(r["ident"], x) for r in done for x in r.get("path_scope", [])])
cause("FILES NAMING THE IDENT, no citation and no document", [(r["ident"], p) for r in done for p in r["outside"]])
print("\nA CITATION IN EACH KIND OF FILE THE DECISIONS NAME (files named, decisions naming them; asked: scope, light hand-in, reader):")
for p in probe:
    said = "; ".join(f"{path}: {'REFUSED' if s else 'ok'}, {'CODE' if code else 'ok'}, {'read' if read else 'UNREAD'}" for path, s, code, read in p["asked"])
    print(f"  {p['kind']} ({p['reader']}): {p['files']} files, {len(p['idents'])} decisions; {cut(said, 330)}")
if last:
    print(f"\nALL {last['together']} CONVERTED TOGETHER, whole-tree checks red: {', '.join(last['red']) or 'none'}")
    for name, text in last["red"].items():
        print(f"  {name}: {cut(text, 300)}")
    print(f"THE PUSH SUITES' SEED: {len(last['held'])} of them copied into it ({', '.join(last['held'])}); those whose files name a path it lacks and a suite names:")
    for ident, hit in last["seed"].items():
        print(f"  {ident}{'' if hit['old'] else ' (converted already)'}: " + "; ".join(f"{s}: {', '.join(p[:6])}" for s, p in hit.items() if s != "old"))
