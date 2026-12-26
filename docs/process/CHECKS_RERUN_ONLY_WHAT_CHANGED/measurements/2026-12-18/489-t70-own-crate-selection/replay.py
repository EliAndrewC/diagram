# Own-crate selection, replayed over commits: python3 -I replay.py <scratch dir> <todo.tsv>, from the tree's root, four at a time. A line of
# todo.tsv is `<commit>\t<crates named, comma-joined>`; each writes <scratch>/sel/<commit>+<line's sum>.txt. The delta is the commit's
# against its first parent; the crates are those named and those whose src/ it changed (S), a crate whose manifest, build.rs or tests/
# it changed marked M. With NAMED=1 in the environment (harness.py) the results go to <scratch>/named/.
import concurrent.futures, hashlib, os, pathlib, subprocess, sys, tempfile

S = pathlib.Path(sys.argv[1])
OUT = S / ("named" if os.environ.get("NAMED") else "sel")
OUT.mkdir(exist_ok=True)


def git(*a):
    return subprocess.run(["git", *a], capture_output=True, check=True).stdout


def one(line):
    c, named = (line.split("\t") + [""])[:2]
    out = OUT / f"{c}+{hashlib.md5(named.encode()).hexdigest()[:8]}.txt"
    with tempfile.TemporaryDirectory(dir=S) as x:
        subprocess.run(["tar", "x", "-C", x], input=git("archive", c, "rust"), check=True)
        diff = pathlib.Path(x, "d")
        diff.write_bytes(git("diff", "--no-renames", "--no-color", "-U0", f"{c}^", c, "--", "rust/*.rs"))
        marks = set()
        for f in git("diff", "--no-renames", "--name-only", f"{c}^", c, "--", "rust").decode().splitlines():
            d = os.path.dirname(f)
            while d and "[package]" not in (pathlib.Path(x, d, "Cargo.toml").read_text() if pathlib.Path(x, d, "Cargo.toml").exists() else ""):
                d = os.path.dirname(d)
            rest = f[len(d) + 1 :]
            if d and rest.startswith("src/") and rest.endswith(".rs"):
                marks.add(("S", d))
            elif d and (rest in ("Cargo.toml", "build.rs") or rest.startswith("tests/")):
                marks.add(("M", d))
        crates = sorted({d for _, d in marks} | {d for d in named.split(",") if d and pathlib.Path(x, d, "Cargo.toml").exists()})
        head = "".join(f"{m} {d}\n" for m, d in sorted(marks))
        done = subprocess.run(["nice", str(S / "replay"), x, str(diff), *crates], capture_output=True, text=True) if crates else None
        out.write_text(head + (done.stdout + done.stderr if done else ""))
    return out.name


todo = sorted({l for l in pathlib.Path(sys.argv[2]).read_text().splitlines() if l.split("\t")[0]})
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    print(len(list(pool.map(one, todo))), "replayed")
