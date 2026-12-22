#!/usr/bin/env python3
# 501 T80: why builders run out of context before their hand-in.
#
# Reads every pool-tree builder session (its first user message opens `BUILDER-BRIEF`) that ended in the window and writes one
# JSON line a session: context at its first call, at its first edit and at its end; the TOKENS each thing brought in; its ten
# largest results; whether it handed in (the pool log's `done` line in its tree, between its first and last row). Tokens are the usage rows' own: between two calls the context grows by G; the first
# call's output (its text, thinking and tool inputs, as far as G holds it) is `own words`, and the rest of G is shared over the
# results and attachments that came between by their bytes. A fall in context (a compaction) shares nothing.
#
# Usage: python3 -I measure.py SINCE_ISO UNTIL_ISO > sessions.jsonl
import glob, json, os, re, sys
from multiprocessing import Pool

CAP = 300_000
ROOT = os.path.expanduser("~/.claude/projects")
SINCE, UNTIL = sys.argv[1], sys.argv[2]
MAKE = re.compile(r"\bmake\s+(?:-\S+\s+)*([a-z][a-z0-9-]*)")
# a shell command that edits the tree: a sed -i, a git mv/rm/apply, a `cat >` to a path outside /tmp, or a script that opens a
# file to write and names a path of the tree
SHELL_EDIT = re.compile(r"\bsed\s+(?:-\S+\s+)*-i(?![^\n;]*/tmp/)|\bgit (?:-C \S+ )?(?:apply|mv|rm)\b|\bcat\s+>>?\s*(?!/tmp|/dev|\$[TWM]\b|\S*l7r-)[\w$.][\w$./-]*[./]")
WRITER = re.compile(r"open\([^)\n]*[\"']w[\"']|write_text\(")
TREE_PATH = re.compile(r"[\"'](?:[\w.$-]+/)*[\w.-]+\.(?:rs|md|toml|json|js|sh|tsv)[\"']")
LOG = "/diagram/.git/builder-pool.log"  # the pool's log: a hand-in is its `done` line, by tree and time
DONE = [(e["utc"], os.path.basename(e["tree"])) for e in (json.loads(l) for l in open(LOG) if '"done"' in l) if e.get("event") == "done" and e.get("handed_in")]


def text_of(c):
    if isinstance(c, str):
        return c
    return "".join(b.get("text", "") if b.get("type") == "text" else json.dumps(b) for b in c or [] if isinstance(b, dict))


def bash_kind(cmd):
    if "container/builder" in cmd and MAKE.search(cmd) is None:
        return "brief and rules"
    m = MAKE.search(cmd)
    if m:
        return "make " + m.group(1)
    if "/tool-results/" in cmd or re.search(r"/tasks/\S+\.output", cmd):
        return "saved output re-read"
    words = {s.split()[0] for s in re.split(r"\n|&&|;|\|", cmd) if s.split()}
    if "cat" in words:
        return "whole-file read"
    if words & {"sed", "head", "tail", "nl", "awk", "cut"}:
        return "part read"
    if words & {"grep", "rg", "find", "ls", "wc"} or "git grep" in cmd:
        return "search"
    return "git" if "git" in words else "shell other"


def kind_of(name, inp):
    if name == "Bash":
        return bash_kind(inp.get("command", ""))
    if name == "Read":
        if "container/builder" in inp.get("file_path", ""):
            return "brief and rules"
        return "part read" if inp.get("offset") or inp.get("limit") else "whole-file read"
    return "tool " + name


def is_edit(name, inp):
    if name in ("Edit", "Write", "NotebookEdit"):
        p = inp.get("file_path", "")
        return not p.startswith("/tmp/") and "l7r-handoffs" not in p and "l7r-reports" not in p
    cmd = inp.get("command", "") if name == "Bash" else ""
    return bool(SHELL_EDIT.search(cmd) or (WRITER.search(cmd) and TREE_PATH.search(cmd)))


def session(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        head = fh.read(400_000)
        if "BUILDER-BRIEF" not in head:
            return None
        fh.seek(0)
        rows = []
        for line in fh:
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
    first = next((r for r in rows if r.get("type") == "user"), None)
    brief = text_of((first or {}).get("message", {}).get("content"))
    stamps = [r["timestamp"] for r in rows if r.get("timestamp")]
    if not brief.startswith("BUILDER-BRIEF") or not stamps or not SINCE <= stamps[-1] < UNTIL:
        return None
    out = {}
    for r in rows:
        if r.get("type") == "assistant":
            m = r["message"]
            out[m.get("id")] = max(out.get(m.get("id"), 0), (m.get("usage") or {}).get("output_tokens", 0))
    kinds, results, tools, pending = {}, [], {}, []
    order, ctxs, turns = [], [], 0
    model, said, typed, whole_ok = None, 0, 0, 0
    edit = None
    tree = os.path.basename(os.path.dirname(path)).rsplit("-worktrees-", 1)[1]
    handed = any(tree == d and stamps[0][:19] <= u[:19] <= stamps[-1][:19] for u, d in DONE)
    cap_ts = None

    def book(growth, prev):
        own = min(out.get(prev, 0), growth)
        kinds["own words"] = kinds.get("own words", 0) + own
        rest, size = growth - own, sum(p[1] for p in pending) or 1
        for kind, n, what, ts in pending:
            t = rest * n / size
            kinds[kind] = kinds.get(kind, 0) + t
            results.append({"kind": kind, "tokens": round(t), "bytes": n, "what": what, "ts": ts, "call": len(order)})

    for r in rows:
        t, msg, ts = r.get("type"), r.get("message") or {}, r.get("timestamp")
        if t == "assistant":
            turns += 1
            model = model or msg.get("model")
            u, mid = msg.get("usage") or {}, msg.get("id")
            c = u.get("input_tokens", 0) + u.get("cache_creation_input_tokens", 0) + u.get("cache_read_input_tokens", 0)
            if (not order or order[-1] != mid) and c:
                if ctxs and c > ctxs[-1]:
                    book(c - ctxs[-1], order[-1])
                order.append(mid)
                ctxs.append(c)
                pending = []
                if c > CAP and cap_ts is None:
                    cap_ts = ts
            for b in msg.get("content") or []:
                if b.get("type") == "text":
                    said += len(b.get("text", "").encode())
                if b.get("type") == "tool_use":
                    typed += len(json.dumps(b.get("input"), ensure_ascii=False).encode())
                    whole_ok += "WHOLE_READ_OK" in str((b.get("input") or {}).get("command", ""))
                    tools[b["id"]] = (b.get("name"), b.get("input") or {})
                    if edit is None and is_edit(b.get("name"), b.get("input") or {}):
                        edit = (ts, len(order), ctxs[-1] if ctxs else 0)
        elif t == "user" and r is not first:
            c = msg.get("content")
            if isinstance(c, str):
                pending.append(("user text", len(c.encode()), "", ts))
                continue
            for b in c or []:
                if b.get("type") != "tool_result":
                    pending.append(("user text", len(json.dumps(b).encode()), "", ts))
                    continue
                name, inp = tools.get(b.get("tool_use_id"), ("?", {}))
                body = text_of(b.get("content"))
                what = inp.get("command") or inp.get("file_path") or json.dumps(inp)[:300]
                pending.append((kind_of(name, inp), len(body.encode()), what, ts))
        elif t == "attachment":
            a = r.get("attachment") or {}
            body = a.get("content")
            if body is None:
                body = a.get("stdout", "") if a.get("type") != "hook_success" else ""
            n = len(text_of(body).encode()) if isinstance(body, (str, list)) else len(json.dumps(body).encode())
            if n:
                pending.append(("attachment", n, str(a.get("type")), ts))
    if not ctxs:
        return None
    m = re.match(r"BUILDER-BRIEF (\S+) (\S+)", brief)
    return {"file": os.path.relpath(path, ROOT), "task": f"{m[1]} {m[2]}", "kind": (re.search(r"KIND=(\S+)", brief) or [0, "?"])[1],
            "resume": "l7r-handoffs/" in brief, "start": stamps[0], "end": stamps[-1], "turns": turns, "calls": len(ctxs),
            "first": ctxs[0], "edit": edit, "last": ctxs[-1], "peak": max(ctxs), "cap_ts": cap_ts, "handed": handed, "model": model, "said": said, "typed": typed, "whole_ok": whole_ok,
            "kinds": {k: round(v) for k, v in kinds.items()}, "results": results, "ctxs": ctxs}


if __name__ == "__main__":
    paths = [p for p in glob.glob(ROOT + "/-diagram--worktrees-*/*.jsonl")]
    with Pool(6) as pool:
        for s in pool.imap_unordered(session, paths):
            if s:
                print(json.dumps(s))
