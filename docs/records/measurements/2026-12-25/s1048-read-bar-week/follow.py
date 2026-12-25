#!/usr/bin/env python3
# S1048: what builders do after builder-confine refuses a read over builder-read-bar.
#
# Reads the transcripts that 501 T80's measure.py listed in sessions.jsonl, and finds each refusal by its own text. A CHAIN is a
# refusal and every later refusal within WIN API calls of it that names a file it named. REPLACED is the bytes the chain's
# first refusal says the call would have read, held to what a Bash result can return (LIMIT). BACK is the bytes of every result
# that is no refusal, from a Bash or Read call naming one of the chain's files (by its name and folder), up to
# WIN API calls after the chain's last refusal. A result holding more than the file counts whole, so BACK is an upper bound; PART
# is the same results, each at the share of the paths its command names that are the chain's.
#
# Usage: python3 -I follow.py sessions.jsonl > chains.jsonl
import json, os, re, sys

ROOT = os.path.expanduser("~/.claude/projects")
WIN = 5
LIMIT = 30_000
SUM = re.compile(r"a builder's call reads at most [\d,]+ bytes of files, all its reads together; this one reads (\d+)")
ONE = re.compile(r"a builder reads a file over [\d,]+ bytes by its part, not whole")
FILE = re.compile(r"^  (/\S+?):? (?:\d+ of its \d+ bytes|\((\d+) bytes)", re.M)


def body(b):
    c = b.get("content")
    return c if isinstance(c, str) else "".join(x.get("text", "") for x in c or [] if isinstance(x, dict))


def events(path):
    ids, tools, out = {}, {}, []
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            m = r.get("message") or {}
            c = m.get("content")
            if r.get("type") == "assistant":
                n = ids.setdefault(m.get("id"), len(ids))
                for b in c or []:
                    if b.get("type") == "tool_use":
                        i = b.get("input") or {}
                        tools[b["id"]] = (n, b.get("name"), i.get("command") or i.get("file_path") or "", r.get("timestamp"))
            elif r.get("type") == "user" and isinstance(c, list):
                for b in c:
                    if b.get("type") == "tool_result" and b.get("tool_use_id") in tools:
                        out.append((*tools[b["tool_use_id"]], body(b)))
    return out


TOKEN = re.compile(r"[\w./$*{},-]*[\w*}]\.(?:rs|md|toml|jsonl?|sh|py|js|tsv|txt|log)\b|\bMakefile\b")


def share(files, cmd):
    # The part of the paths a command names that are the chain's: a path matches by its name and, where both show one, its folder.
    toks = TOKEN.findall(cmd)
    ends = {(os.path.basename(f), os.path.basename(os.path.dirname(f))) for f in files}

    def hit(t):
        d = os.path.basename(os.path.dirname(t))
        return any(os.path.basename(t) == n and (not d or "$" in d or d == p) for n, p in ends)
    return sum(map(hit, toks)) / len(toks) if toks else 0


def allowed(ev):
    # The control: a read result over 8,200 bytes that no bar refused, and what the next WIN calls read of the files it named.
    out = []
    for i, (n, name, cmd, ts, text) in enumerate(ev):
        size = len(text.encode())
        toks = set(TOKEN.findall(cmd))
        if name != "Bash" or size <= 8200 or not toks or "make " in cmd or "BLOCKED" in text or not re.search(r"\b(cat|sed -n|head|tail|nl)\b", cmd):
            continue
        files = {t if t.startswith("/") else "/" + t for t in toks}
        again = sum(len(x.encode()) * share(files, c) for m, w, c, _, x in ev[i + 1:] if n < m <= n + WIN and w in ("Bash", "Read") and "make " not in c)
        out.append({"form": "allowed", "ts": ts, "replaced": min(size, LIMIT), "part": again})
    return out


def chains(ev):
    open_, done = [], []
    for n, name, cmd, ts, text in ev:
        s, o = SUM.search(text), ONE.search(text)
        if s or o:
            found = FILE.findall(text)
            files = {f for f, _ in found}
            size = int(s[1]) if s else sum(int(b or 0) for _, b in found)
            old = next((c for c in reversed(open_) if n - c["last"] <= WIN and c["files"] & files), None)
            if old:
                old["files"] |= files
                old["last"], old["refusals"] = n, old["refusals"] + 1
                old["message"] += len(text.encode())
                old["retyped"] += len(cmd.encode())
            else:
                open_.append({"ts": ts, "form": "call" if s else "file", "first": n, "last": n, "files": files, "asked": size,
                              "refusals": 1, "message": len(text.encode()), "retyped": len(cmd.encode()), "back": 0, "reads": 0, "calls": set(), "ok": 0, "later": 0, "part": 0,
                              "cmd": cmd[:400]})
            continue
        if name not in ("Bash", "Read"):
            continue
        for c in open_:
            part = share(c["files"], cmd) if n >= c["first"] and "make " not in cmd else 0
            if not part:
                continue
            size = len(text.encode())
            if n - c["last"] <= WIN:
                c["part"] += size * part
            if n - c["last"] <= WIN:
                c["back"] += size
                c["reads"] += 1
                c["calls"].add(n)
                c["ok"] += "WHOLE_READ_OK" in cmd
                c["retyped"] += len(cmd.encode())
                break
            c["later"] += size
            break
    return open_


if __name__ == "__main__":
    for line in open(sys.argv[1]):
        s = json.loads(line)
        p = os.path.join(ROOT, s["file"])
        if not os.path.exists(p):
            print("gone " + s["file"], file=sys.stderr)
            continue
        ev = events(p)
        for c in allowed(ev):
            print(json.dumps({**c, "file": s["file"], "model": s["model"], "kind": s["kind"]}))
        for c in chains(ev):
            c.update(files=sorted(c["files"]), calls=len(c["calls"]), replaced=min(c["asked"], LIMIT), file=s["file"], task=s["task"], kind=s["kind"])
            print(json.dumps(c))
