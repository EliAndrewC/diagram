"""A dry run of the process-decision conversion's tools over every decision still in the old layout (495 T87).

dry_run.py <repository> <scratch dir> <out.jsonl> [IDENT ...] [TOGETHER]: in shared clones of the repository made under the scratch dir, and
changing nothing in it, each old-layout decision is converted mechanically - its directory in the new layout with two made-up
rules, a rule citation above each citation it has and in each file its ident.json names, one `Asserts` line a test - and the
project's own built checks are asked of the result. One JSON row an ident; report.py groups them."""
import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from queue import Queue

repo, scratch, out = (os.path.abspath(p) for p in sys.argv[1:4])
CLONES = 3
FEATURE = "900-dry-run"
LAUNCHER = "scripts/gates/l7r-gate.sh"
RULES = ("first_rule", "second_rule")
CITED = ("rust/gate/", "rust/guard/", "scripts/", "Makefile", ".claude/agents/", "docs/")
# the caller's own build and tree would be read in place of the clone's
HERE = {k: v for k, v in os.environ.items() if not k.startswith("L7R_GATE_")}
NAME = r"(?:`[A-Za-z]\w*(?:\.[a-z][a-z0-9_]*)?`|[A-Za-z]\w*(?:\.[a-z][a-z0-9_]*)?)"
MARK = {"rs": r"(?:^|\s)//[/!]?", "md": r"<!--", "#": r"(?:^|\s)#+"}


def sh(cwd, *args, env=None, ok=True):
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, errors="replace", timeout=300, env={**HERE, "L7R_GATE_TREE": str(cwd), **(env or {})})
    if ok and p.returncode:
        raise RuntimeError(f"{args}: {p.stdout}{p.stderr}")
    return p


def built(*words):
    return sh(repo, "scripts/gates/l7r-gate.sh", *words, env={"L7R_GATE_PRINT_FRESH": "1"}).stdout.strip()


GATE, RUST = built("check"), built("rust", "comments")
SOURCE = sh(repo, "git", "rev-parse", "HEAD").stdout.strip()


def kind(path):
    base = path.rsplit("/", 1)[-1]
    return base.rsplit(".", 1)[1] if "." in base else base if base == "Makefile" else "(none)"


def form(path):
    """The comment form the citations' reader (claims process/cite.rs) reads a file of this kind in, none for a kind it passes over."""
    k = kind(path)
    return "rs" if k == "rs" else "md" if k == "md" else "#" if k in ("sh", "bash", "toml", "mk", "Makefile", "(none)") else None


def citation(path, line, ident):
    """How `line` of `path` cites `ident`: own-line, trailing, unread (the scope reads it and the citations' reader does not)."""
    at = line.find("PROCESS:")
    if at < 0 or not re.search(rf"\b{ident}\b", line[at:]):
        return None
    f = form(path)
    if f and path.startswith(CITED):
        for m in re.finditer(MARK[f] + rf"\s*PROCESS:\s*({NAME}(?:\s*,\s*{NAME})*)", line):
            if re.search(rf"\b{ident}\b", m.group(1)):
                return "own-line" if not line[: m.start()].strip() else "trailing"
    return "unread"


def comment(path, words, indent=""):
    k = kind(path)
    if k in ("rs", "js"):
        return f"{indent}// {words}\n"
    return f"{indent}<!-- {words} -->\n" if k == "md" else f"{indent}# {words}\n"


def lines(root, path):
    with open(os.path.join(root, path), errors="surrogateescape") as f:
        return f.readlines()


def write(root, path, text):
    at = os.path.join(root, path)
    os.makedirs(os.path.dirname(at), exist_ok=True)
    with open(at, "w", errors="surrogateescape") as f:
        f.write(text)


def directory(root, ident):
    """The ident's directory put in the new layout, its card two rules, why.md each path its decision.md names."""
    d = f"docs/process/{ident}"
    old = "".join(lines(root, f"{d}/decision.md"))
    named = {w.strip("`'\".,;:()[]") for w in re.split(r"[\s|]+", old) if "/" in w} | set(re.findall(r"`([^`\s]+/[^`\s]*)`", old))
    named = [n for n in sorted(named) if n and "_OK" not in n and "clone" not in n]
    data = json.loads("".join(lines(root, f"{d}/ident.json")))
    data["summary"] = "A made-up summary of the dry run"
    data["self_assessment"] = [{"kind": "tool", "what": "the dry run's made-up measurement"}]
    write(root, f"{d}/ident.json", json.dumps(data, indent=2) + "\n")
    write(root, f"{d}/CLAUDE.md", data["summary"] + "\n\n" + "".join(f"- `{r}`: a made-up rule.\n" for r in RULES))
    write(root, f"{d}/why.md", "Made-up reasons.\n\n" + "".join(f"- `first_rule`: `{n}`\n" for n in named))
    write(root, f"{d}/history.md", "## Made up (2026-12-20)\n\n- **Weighed**: a\n- **Taken**: `first_rule`\n- **Rejected**: b\n- **Reopens**: c\n"
          "- **Measurements**:\n  - `measurements/results/2026-12-20T00-00-00Z/`: made up\n")
    write(root, f"{d}/measurements/results/2026-12-20T00-00-00Z/commands.txt", "true\n")
    os.remove(os.path.join(root, f"{d}/decision.md"))
    return data


def mentions(root, ident):
    got = sh(root, "git", "grep", "-lwF", ident, "--", ".", ":!specs", f":!docs/process/{ident}", ok=False).stdout.split("\n")
    return [p for p in got if p]


def cite(root, ident, data, row):
    """A rule's citation written above each citation that is read, and in each file the ident.json names that has none."""
    sites, unread, refs = [], [], set()
    for path in mentions(root, ident):
        if path.endswith("/refs.json"):
            continue
        new, had = [], False
        for line in lines(root, path):
            how = citation(path, line, ident)
            if how == "unread":
                unread.append([path, kind(path), path.startswith(CITED), line.strip()[:160]])
            elif how:
                had = True
                sites.append([path, kind(path), how])
                new.append(comment(path, f"PROCESS: {ident}.first_rule", re.match(r"\s*", line.rstrip("\n")).group()))
            new.append(line)
        if had:
            refs.add(path)
            write(root, path, "".join(new))
    named = {str(v.get("at") or "").split(":")[0] for v in data.get("values", [])}
    enforced = data.get("enforcement", [])
    for e in enforced if isinstance(enforced, list) else []:  # {"none": "<why>"} where nothing enforces it
        named |= set(re.findall(r"[\w.-]+(?:/[\w.-]+)+|Makefile", e.get("what", "")))
    fresh = []
    for path in sorted(named - refs):
        if not os.path.isfile(os.path.join(root, path)) or path.startswith(f"docs/process/{ident}/"):
            continue
        k = kind(path)
        fresh.append([path, k])
        if k in ("json", "jsonl", "txt", "html"):
            continue
        was = lines(root, path)
        new = comment(path, f"PROCESS: {ident}.second_rule")
        at = len(was) if k == "md" else 1 if was and was[0].startswith("#!") else 0
        write(root, path, "".join(was[:at] + [new] + was[at:]))
    row.update(sites=sites, unread=unread, fresh=fresh)


def state(root, ident, files):
    """An `Asserts` line naming a rule put above each test of `files` (a suite: after each section's heading)."""
    for path in files:
        new = []
        for line in lines(root, path):
            if path.endswith(".sh"):
                new.append(line)
                if re.match(r'\s*(?:echo\s+"\d+\.\s|#\s-{3}\s)', line):
                    new.append(f"# Asserts {ident}.first_rule.\n")
            else:
                if line.strip() == "#[test]":
                    new.append(line[: len(line) - len(line.lstrip())] + f"// Asserts {ident}.first_rule.\n")
                new.append(line)
        if path.endswith(".sh") and len(new) == len(lines(root, path)):  # a suite with no section heading: above its first line of code
            at = next((i for i, l in enumerate(new) if l.strip() and not l.startswith("#")), 0)
            new.insert(at, f"# Asserts {ident}.first_rule.\n")
        write(root, path, "".join(new))


def ask(root, base, *words):
    p = sh(root, GATE, *words, env={"L7R_DELTA_BASE": base}, ok=False)
    return p.returncode, (p.stdout + p.stderr)


def problems(root, base):
    code, text = ask(root, base, "check", "process-idents", root)
    return [l.strip() for l in text.split("\n") if l.strip() and "check-process-idents: ok" not in l], code


def code_files(root, base):
    """The files `rust comments` (the light hand-in's rule) reads as code: it names three, so those are put back and it is asked again."""
    found = []
    while True:
        said = sh(root, RUST, "comments", "--base", base, ok=False).stderr
        m = re.search(r"change more than comments \((.*?)\)", said)
        if not m:
            return found if "change only comments" in said else found + ["?" + said[:200]]
        now = [f for f in m.group(1).removesuffix(" ...").split(", ") if f]
        if not set(now) - set(found):
            return found + ["?" + said[:200]]
        found += now
        for f in now:
            if sh(root, "git", "cat-file", "-e", f"{base}:{f}", ok=False).returncode:
                os.remove(os.path.join(root, f))
            else:
                sh(root, "git", "checkout", "-q", base, "--", f)


def commit(root, task):
    sh(root, "git", "add", "-A")
    sh(root, "git", "commit", "-q", "--no-verify", "--allow-empty", "-m", f"900 {task}: a dry conversion")
    head = sh(root, "git", "rev-parse", "HEAD").stdout.strip()
    sh(root, "git", "update-ref", f"refs/dry/{task}", head)


def scope(root, task):
    """The close-out's and the hand-in's scope reading of the task's commit: its refusals that name a file."""
    text = ask(root, "HEAD", "plan", "procedure-close", FEATURE, task, "/dev/null", "/dev/null")[1]
    told = r"is outside docs/process/|changes more than|is not what make|could not be read|no commit carries"
    return [l.strip() for l in text.split("\n") if re.search(told, l)] if "closes out with evidence missing" in text else ["?" + text[:300]]


def convert(root, base, number, ident):
    sh(root, "git", "checkout", "-q", "-f", "--detach", base)
    sh(root, "git", "clean", "-qfdx")
    t0, task = time.time(), f"T{number}"
    row = {"ident": ident}
    row["bytes"] = len("".join(lines(root, f"docs/process/{ident}/decision.md")).encode())
    data = directory(root, ident)
    cite(root, ident, data, row)
    row["paths_left"] = [l for l in sh(root, "git", "grep", "-nF", f"docs/process/{ident}/decision.md", "--", ".", ":!specs", ":!docs/records",
                                       ":!*/refs.json", ok=False).stdout.split("\n") if l]
    sh(root, "git", "add", "-A")
    row["size"] = {}
    for name, words in (("file-scale", ["--delta", root]), ("md-size", ["--base", base]), ("house-style-delta", [root]), ("comment-form", ["--delta", root])):
        code, text = ask(root, base, "check", name, *words)
        if code:
            row["size"][name] = text.strip()[:1500]
    refs = ask(root, base, "check", "process-idents", "--refs", ident, root)
    row["refs"] = refs if refs[0] else 0
    tests = []
    for p in problems(root, base)[0]:
        m = re.search(r"(\S+): (\d+) tests? of the code citing", p)
        if m:
            tests.append([m.group(1), int(m.group(2))])
    row["tests"] = tests
    state(root, ident, [f for f, _ in tests if os.path.isfile(os.path.join(root, f))])
    ask(root, base, "check", "process-idents", "--prune", root)
    ask(root, base, "check", "process-idents", "--refs", ident, root)
    row["problems"], row["code"] = problems(root, base)
    gaps = ask(root, base, "check", "process-idents", "--history-gaps", ident, root)
    row["gaps"] = [gaps[0], gaps[1].count("\n")]
    commit(root, task)
    row["scope"] = scope(root, task)
    row["light"] = code_files(root, base)
    # the same citations edited where they stand, in place of a line above
    sh(root, "git", "checkout", "-q", "-f", "--detach", base)
    for path in {s[0] for s in row["sites"]}:
        write(root, path, "".join(re.sub(rf"\b{ident}\b(?!\.)", f"{ident}.first_rule", l) if citation(path, l, ident) in ("own-line", "trailing") else l
                                  for l in lines(root, path)))
    commit(root, f"T{number + 500}")
    row["in_place"] = scope(root, f"T{number + 500}")
    # each path to the decision.md the conversion takes away, outside its directory, pointed at why.md
    old_path, row["path_scope"] = f"docs/process/{ident}/decision.md", []
    where = sorted({l.split(":")[0] for l in row["paths_left"]})
    if where:
        sh(root, "git", "checkout", "-q", "-f", "--detach", base)
        for path in where:
            write(root, path, "".join(lines(root, path)).replace(old_path, old_path.replace("decision", "why")))
        commit(root, f"T{number + 1500}")
        row["path_scope"] = scope(root, f"T{number + 1500}")
    cited = {s[0] for s in row["sites"]}
    row["outside"] = [p for p in mentions(root, ident) if form(p) and not p.startswith(("docs/", "research/")) and p not in cited]
    row["seconds"] = round(time.time() - t0, 1)
    return row


def kinds(root, base, old):
    """Each kind of file the decisions name, in and outside the directories the citations' reader walks: one citation written into the
    first three such files, and whether the scope, the light hand-in and the reader (refs.json's `citations`) each take it."""
    sh(root, "git", "checkout", "-q", "-f", "--detach", base)
    sh(root, "git", "clean", "-qfdx")
    named = {}
    for ident in old:
        own = "".join("".join(lines(root, f"docs/process/{ident}/{f}")) for f in ("decision.md", "history.md", "ident.json"))
        for path in sorted(set(re.findall(r"[\w.-]+(?:/[\w.-]*\w)+|Makefile", own))):
            if os.path.isfile(os.path.join(root, path)) and not path.startswith(("docs/process/", "docs/records/", "specs/")):
                k = kind(path)
                if "." not in path.rsplit("/", 1)[-1] and k != "Makefile":
                    k = "(none, #!)" if lines(root, path)[0].startswith("#!") else "(none)"
                named.setdefault((k, "read" if path.startswith(CITED) else "unread"), {}).setdefault(path, []).append(ident)
    ident, put = old[0], {}
    for key, paths in named.items():
        for path in list(paths)[:3]:
            was = lines(root, path)
            at = len(was) if kind(path) == "md" else 1 if was and was[0].startswith("#!") else 0
            write(root, path, "".join(was[:at] + [comment(path, f"PROCESS: {ident}")] + was[at:]))
            put[path] = key
    directory(root, ident)
    ask(root, base, "check", "process-idents", "--refs", ident, root)
    read = {c["file"] for c in json.loads("".join(lines(root, f"docs/process/{ident}/refs.json")))["citations"]}
    commit(root, "T1000")
    refused = {line.split(" ")[0]: line for line in scope(root, "T1000")}
    light = code_files(root, base)
    return {"kinds": [{"kind": k, "reader": where, "files": len(paths), "idents": sorted({i for v in paths.values() for i in v}),
                       "asked": [[p, p in refused, p in light, p in read] for p in put if put[p] == (k, where)]} for (k, where), paths in sorted(named.items())]}


def together(root, base, old):
    """Every decision converted in one tree: the whole-tree checks that turn red, and the push suites' seed (T85's fault) - each decision
    copied into it whose files name a path the seed lacks and a suite's own text then names, so its refs.json may go stale there."""
    sh(root, "git", "checkout", "-q", "-f", "--detach", base)
    sh(root, "git", "clean", "-qfdx")
    for ident in old:
        cite(root, ident, directory(root, ident), {})
    row = {"together": len(old), "red": {}, "seed": {}}
    for name in ("process-coverage", "research-pointers", "gm-attributions", "stale-dirs", "measurement-doc", "procedures"):
        code, text = ask(root, base, "check", name, root)
        if code:
            row["red"][name] = text.strip()[:1500]
    seed = os.path.join(scratch, "seed")
    sh(scratch, "rm", "-rf", seed)
    sh(scratch, "git", "init", "-q", "-b", "main", seed)
    sh(seed, "cp", "-r", os.path.join(root, "scripts"), "scripts")
    write(seed, "docs/settings/switches.json", "{}\n")
    write(seed, "pool/x/a.py", "def a(): return 1\n")
    baseline = "docs/settings/process-citation-baseline.jsonl"
    write(seed, baseline, "".join(l for l in lines(root, baseline) if re.search(r'"file": ?"scripts/', l)))
    sh(seed, "bash", "-c", f'HERE={root}/tests/hooks; source "$HERE/cited-idents.sh"; cited_idents .')
    held = sorted(os.listdir(os.path.join(seed, "docs/process")))
    sh(seed, "git", "add", "-A")
    row["held"] = [h for h in held if h in old]
    for suite in ("sync-with-main", "clone-sync-hooks"):
        texts = [f for f in os.listdir(os.path.join(root, "tests/hooks")) if f.endswith(".sh") and suite in f]
        words = "".join("".join(lines(root, f"tests/hooks/{f}")) for f in texts)
        words = "\n".join(l for l in words.split("\n") if not l.lstrip().startswith("#") and re.search(r"mkdir|>|touch|cp ", l))  # what it makes
        told = set(re.findall(r"(?<![\w./])(?:docs|specs|rust|pool|l7r|research|tests|scripts|\.claude|\.specify)(?:/[\w.-]*\w)+", words))
        told |= {t.rsplit("/", n)[0] for t in told for n in range(1, t.count("/") + 1)}
        told = {t for t in told if not os.path.exists(os.path.join(seed, t))}
        for ident in held:
            d = os.path.join(seed, "docs/process", ident)
            own = "".join("".join(lines(seed, os.path.relpath(os.path.join(at, f), seed))) for at, _, fs in os.walk(d) for f in fs if f != "refs.json")
            hits = sorted(t for t in told if re.search(rf"(?<![\w./-]){re.escape(t)}/?(?![\w/-]|\.\w)", own))
            if hits:
                row["seed"].setdefault(ident, {"old": ident in old})[suite] = hits
    return row


def main():
    base = os.path.join(scratch, "0")
    old = sorted(d for d in os.listdir(os.path.join(repo, "docs/process")) if os.path.isfile(os.path.join(repo, "docs/process", d, "decision.md")))
    wanted = [i for i in sys.argv[4:] if i != "TOGETHER"] or old
    free = Queue()
    start = ""
    for n in range(min(CLONES, len(wanted))):
        root = os.path.join(scratch, str(n))
        if not os.path.isdir(root):
            sh(scratch, "git", "clone", "-q", "--shared", "--single-branch", "--no-checkout", "--no-tags", repo if n == 0 else base, root)
            for key, value in (("user.name", "dry"), ("user.email", "dry@example.invalid"), ("gc.auto", "0"), ("core.hooksPath", "/dev/null")):
                sh(root, "git", "config", key, value)
        if n == 0:
            sh(root, "git", "reset", "-q", "--hard")
            sh(root, "git", "clean", "-qfdx")  # what a stopped run left would be committed into the start
            sh(root, "git", "checkout", "-q", "-f", "--detach", SOURCE)
            tasks = [f"- [ ] T{i + t} [procedure: process-decision-conversion] convert `{x}`\n" for t in (0, 500, 1500) for i, x in enumerate(old, 1)]
            tasks.append(f"- [ ] T1000 [procedure: process-decision-conversion] convert `{old[0]}`\n")
            write(root, f"specs/{FEATURE}/tasks.md", "# Tasks\n\n" + "".join(tasks))
            # the clone's launcher runs the built binaries, so a check that calls it (the scope's regeneration) never starts a compile
            first, *rest = lines(root, LAUNCHER)
            write(root, LAUNCHER, first + f'[ "${{1:-}}" = rust ] && {{ shift; exec "{RUST}" "$@"; }}; exec "{GATE}" "$@"\n' + "".join(rest))
            sh(root, "git", "add", "-A")
            sh(root, "git", "commit", "-q", "--no-verify", "-m", "the dry run's feature")
            start = sh(root, "git", "rev-parse", "HEAD").stdout.strip()
            sh(root, "git", "update-ref", "refs/heads/dry", start)
        else:
            sh(root, "git", "fetch", "-q", base, "+refs/heads/dry:refs/dry/base")
            sh(root, "git", "checkout", "-q", "-f", "--detach", start)
        free.put(root)
    at_start = problems(base, start)[0]

    def one(ident):
        root = free.get()
        try:
            return convert(root, start, old.index(ident) + 1, ident)
        except Exception as e:  # one decision's fault is its own row, never the run's end
            return {"ident": ident, "error": repr(e)[:800]}
        finally:
            free.put(root)

    with ThreadPoolExecutor(free.qsize()) as pool, open(out, "w") as f:
        f.write(json.dumps({"source": SOURCE, "gate": GATE, "decisions": len(old), "asked": len(wanted), "at_start": at_start}) + "\n")
        for got in as_completed([pool.submit(one, i) for i in wanted]):
            f.write(json.dumps(got.result()) + "\n")
            f.flush()
        if len(wanted) == len(old) or "TOGETHER" in sys.argv:
            f.write(json.dumps(kinds(base, start, old)) + "\n")
            f.write(json.dumps(together(base, start, old)) + "\n")


main()
