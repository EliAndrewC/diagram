# Of the runs refused for a test naming no rule: those whose every refused test stands in a file that no code citing the decision reaches,
# asked only because a test of that file names a rule of it on an Asserts line (python3 -I siblings.py <repository> <since> <until> <commit>,
# UTC), read from the builders' transcripts, the citations as <commit> holds them.
import collections, datetime, functools, glob, json, os, re, subprocess, sys

REPO, SINCE, UNTIL, COMMIT = sys.argv[1:5]
began = datetime.datetime.fromisoformat(SINCE + "+00:00").timestamp()
REFUSED = r"check-process-idents: (\S+): \d+ tests? of the code citing (\w+) names no rule of its card: (.*?) - "


def git(*args):
    return subprocess.run(["git", "-C", REPO, *args], capture_output=True, text=True).stdout


@functools.lru_cache(None)
def code(ident):
    # the code files that cite the decision, or name a rule of it off an Asserts line
    out = set()
    for line in git("grep", "-n", ident, COMMIT, "--", "rust", "scripts", "tests").splitlines():
        _, file, _, text = line.split(":", 3)
        cites = re.search(r"PROCESS: [^\n]*" + ident, text) or (ident + "." in text and "Asserts" not in text)
        if cites and file.endswith((".rs", ".sh")):
            out.add(file)
    return out


def reached(test, ident):
    for file in code(ident):
        if file == test:
            return True
        if file.startswith("rust/guard/") and "src/guards/" in file:
            guard = file.split("src/guards/")[1].split("/")[0].removesuffix(".rs").replace("_", "-")
            if test == f"tests/hooks/test-{guard}.sh":
                return True
        if not file.endswith(".rs"):
            continue
        parent, name = os.path.split(file[:-3])
        module = parent if name in ("mod", "lib", "main") else file[:-3]
        if test == module + "/tests.rs" or test.startswith(module + "/tests/") or test == f"{parent}/tests/{name}.rs":
            return True
    return False


runs, seen = [], set()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(f) < began:
        continue
    for line in open(f, errors="replace"):
        if "names no rule of its card" not in line:
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if not SINCE <= d.get("timestamp", "") < UNTIL:
            continue
        content = (d.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if b.get("type") != "tool_result" or b["tool_use_id"] in seen:
                continue
            seen.add(b["tool_use_id"])
            x = b.get("content") or ""
            x = x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x)
            found = re.findall(REFUSED, x)
            if found and "stopped before compiling" in x:
                runs.append((f, found))
by_run, tests, done = collections.Counter(), collections.Counter(), set()
for f, found in runs:
    hit = [reached(file, ident) for file, ident, _ in found]
    by_run["by an Asserts line alone" if not any(hit) else "by code" if all(hit) else "by both"] += 1
    for (file, ident, names), h in zip(found, hit):
        if (f, file, ident) not in done:
            tests["by code" if h else "by an Asserts line alone"] += len(names.split(", "))
        done.add((f, file, ident))
print(f"{len(runs)} refused runs, their tests asked {dict(by_run)}")
print(f"tests, each file and decision once a session: {dict(tests)}")
