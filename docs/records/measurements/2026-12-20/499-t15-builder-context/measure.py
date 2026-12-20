#!/usr/bin/env python3
# 499 T15: what fills a pool builder's context, and what a restart costs.
#
# Reads every pool-tree session transcript (~/.claude/projects/-diagram--worktrees-*/*.jsonl) whose first
# user message opens `BUILDER-BRIEF`, and writes one JSON line a session to stdout: its task, start and end,
# API calls (distinct assistant message ids), peak context (input + cache creation + cache read of the
# call), tokens spent (the same summed over calls, plus output; `make spent`'s fold), whether it met the
# 300,000-token cap, and the bytes of what entered its context by kind - each tool result by its tool and
# form, attachments by type, the assistant's own text, tool inputs and thinking.
#
# Usage: python3 -I measure.py SINCE_ISO > sessions.jsonl
import glob
import json
import os
import re
import sys

CAP = 300_000
ROOT = os.path.expanduser("~/.claude/projects")


def text_of(content):
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        out = []
        for c in content:
            if isinstance(c, dict) and c.get("type") == "text":
                out.append(c.get("text", ""))
            elif isinstance(c, dict):
                out.append(json.dumps(c))
        return "".join(out)
    return ""


MAKE = re.compile(r"\bmake\s+(?:-\S+\s+)*([a-z][a-z0-9-]*)")


def bash_kind(cmd):
    m = MAKE.search(cmd)
    if m:
        return "make " + m.group(1)
    # A call is classed by every command in it (split at newlines, `&&`, `;` and `|`), not its first word: most
    # builders open with `cd <dir>` and batch several reads in one call.
    if "/tool-results/" in cmd or re.search(r"/tasks/\S+\.output", cmd):
        return "re-read of a saved output"
    words = {seg.split()[0] for seg in re.split(r"\n|&&|;|\|", cmd) if seg.split()}
    if "cat" in words:
        return "shell read whole (cat)"
    if words & {"sed", "head", "tail", "nl", "awk", "cut"}:
        return "shell read part (sed, head, tail)"
    if words & {"grep", "rg", "find", "ls", "wc"}:
        return "shell search (grep, find, ls)"
    if "git" in words:
        return "git"
    return "shell other"


def names_of(text):
    # The kinds of file a call names, for the shell reads: a call naming several counts under each.
    out = []
    for key, pat in (("builder rules", r"scripts/container/builder"), ("plan or tasks", r"specs/\S*(plan|tasks)"),
                     ("other specs", r"specs/"), ("rust source", r"\.rs\b|rust/"), ("docs", r"docs/|CLAUDE\.md"),
                     ("saved output", r"tool-results/|\.output\b")):
        if re.search(pat, text):
            out.append(key)
    return out or ["other"]


def read_form(inp):
    path = inp.get("file_path", "")
    part = "part" if (inp.get("offset") or inp.get("limit")) else "whole"
    if "/specs/" in path and path.endswith(".md"):
        where = "specs md"
    elif path.endswith(".md"):
        where = "other md"
    elif path.endswith(".rs"):
        where = "rust"
    else:
        where = "other"
    return part, where, path


def session(path, since):
    brief = None
    first_ts = last_ts = None
    calls = {}
    tools = {}
    kinds = {}
    reads = []
    results = []
    first_edit_ts = None
    first_edit_call = None
    order = []

    def add(kind, n):
        k = kinds.setdefault(kind, [0, 0])
        k[0] += n
        k[1] += 1

    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            ts = r.get("timestamp")
            if ts:
                first_ts = first_ts or ts
                last_ts = ts
            t = r.get("type")
            msg = r.get("message") or {}
            if t == "user":
                c = msg.get("content")
                if brief is None:
                    s = text_of(c)
                    if not s.startswith("BUILDER-BRIEF"):
                        return None
                    brief = s
                    add("brief", len(s.encode()))
                    continue
                if isinstance(c, str):
                    add("user text", len(c.encode()))
                    continue
                for b in c or []:
                    if b.get("type") != "tool_result":
                        add("user text", len(json.dumps(b).encode()))
                        continue
                    body = text_of(b.get("content"))
                    n = len(body.encode())
                    name, inp = tools.get(b.get("tool_use_id"), ("?", {}))
                    if name == "Read":
                        part, where, p = read_form(inp)
                        kind = f"Read {part} {where}"
                        reads.append({"path": p, "part": part, "bytes": n})
                    elif name == "Bash":
                        kind = "Bash " + bash_kind(inp.get("command", ""))
                    else:
                        kind = name
                    add("result: " + kind, n)
                    results.append({"kind": kind, "bytes": n, "ts": ts, "names": names_of(inp.get("command", "") if name == "Bash" else inp.get("file_path", ""))})
            elif t == "assistant":
                mid = msg.get("id")
                u = msg.get("usage") or {}
                ctx = u.get("input_tokens", 0) + u.get("cache_creation_input_tokens", 0) + u.get("cache_read_input_tokens", 0)
                if mid not in calls:
                    order.append(mid)
                calls[mid] = (ctx, u.get("output_tokens", 0), ts)
                for b in msg.get("content") or []:
                    bt = b.get("type")
                    if bt == "tool_use":
                        tools[b["id"]] = (b.get("name"), b.get("input") or {})
                        add("assistant tool input", len(json.dumps(b.get("input")).encode()))
                        if first_edit_ts is None and b.get("name") in ("Edit", "Write", "NotebookEdit"):
                            p = (b.get("input") or {}).get("file_path", "")
                            if not p.startswith("/tmp/") and "l7r-handoffs" not in p and "l7r-reports" not in p:
                                first_edit_ts = ts
                                first_edit_call = len(order)
                    elif bt == "text":
                        add("assistant text", len(b.get("text", "").encode()))
                    elif bt == "thinking":
                        add("assistant thinking", len(b.get("thinking", "").encode()))
            elif t == "attachment":
                a = r.get("attachment") or {}
                body = a.get("content")
                if body is None:
                    body = a.get("stdout", "") if a.get("type") != "hook_success" else ""
                add("attachment: " + str(a.get("type")), len(text_of(body).encode()) if not isinstance(body, str) else len(body.encode()))
    if brief is None or (last_ts or "") < since:
        return None
    m = re.match(r"BUILDER-BRIEF (\S+) (\S+)", brief)
    resume = bool(re.search(r"(?m)^(RESUME|Resume|HANDOFF|Handoff)|l7r-handoffs/", brief))
    peak = max((c[0] for c in calls.values()), default=0)
    spent = sum(c[0] + c[1] for c in calls.values())
    out = {
        "file": os.path.relpath(path, ROOT),
        "feature": m.group(1),
        "task": m.group(2),
        "kind": (re.search(r"KIND=(\S+)", brief) or [None, "?"])[1],
        "resume": resume,
        "start": first_ts,
        "end": last_ts,
        "calls": len(calls),
        "peak_context": peak,
        "last_context": calls[order[-1]][0] if order else 0,
        "spent": spent,
        "capped": peak > CAP,
        "first_edit_ts": first_edit_ts,
        "first_edit_call": first_edit_call,
        "first_context": calls[order[0]][0] if order else 0,
        "context_at_first_edit": calls[order[first_edit_call - 1]][0] if first_edit_call else 0,
        "tokens_to_first_edit": sum(calls[i][0] + calls[i][1] for i in order[: first_edit_call or 0]),
        "kinds": kinds,
        "reads": reads,
        "results": results,
    }
    return out


def main():
    since = sys.argv[1]
    for path in sorted(glob.glob(os.path.join(ROOT, "-diagram--worktrees-*", "*.jsonl"))):
        if os.path.getmtime(path) < 0:
            continue
        s = session(path, since)
        if s:
            print(json.dumps(s))


if __name__ == "__main__":
    main()
