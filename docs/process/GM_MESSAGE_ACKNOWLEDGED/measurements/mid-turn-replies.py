# The messages the GM typed mid-turn in the coordinating session's transcripts, and whether a line of text followed each in time.
# Run: python3 -I mid-turn-replies.py <since, ISO UTC> <until, ISO UTC> <transcript.jsonl>...   (LIST as the last word names each)
# A message's two answers are the two assistant messages after it reached the session: the notice rides on the first one's tool call,
# so a line in either stands before the call after the notice. A new prompt ends the count for a message still open.
import json
import sys

args = sys.argv[1:]
show = args[-1] == "LIST"
since, until, *paths = args[: -1 if show else None]
rows, seen = [], set()

for path in paths:
    opened = []
    for line in open(path, encoding="utf-8", errors="replace"):
        note = "GM MESSAGE (" in line and '"hook_additional_context"' in line
        if not (note or '"queued_command"' in line or (opened and ('"assistant"' in line or '"user"' in line))):
            continue
        try:
            rec = json.loads(line)
        except ValueError:
            continue
        kind, att = rec.get("type"), rec.get("attachment") or {}
        if rec.get("isSidechain"):
            continue
        if kind == "attachment" and att.get("type") == "queued_command" and (att.get("origin") or {}).get("kind") == "human":
            at = rec.get("timestamp", "")
            if since <= at < until and at not in seen:
                seen.add(at)
                opened.append({"at": at, "ids": [], "text": False, "call": False, "told": False, "refused": False})
        elif kind == "attachment" and att.get("type") == "hook_additional_context":
            for m in opened:
                if any(f"GM MESSAGE ({m['at'][11:16]}Z" in c for c in att.get("content", []) if isinstance(c, str)):
                    m["told"] = True
        elif kind == "assistant":
            msg = rec.get("message") or {}
            for m in list(opened):
                if msg.get("id") not in m["ids"]:
                    if len(m["ids"]) == 2:
                        opened.remove(m)
                        rows.append(m)
                        continue
                    m["ids"].append(msg.get("id"))
                for b in msg.get("content") or []:
                    if b.get("type") == "text" and b.get("text", "").strip():
                        m["text"] = True
                    m["call"] |= b.get("type") == "tool_use"
        elif kind == "user" and not rec.get("isMeta"):
            body = (rec.get("message") or {}).get("content")
            if isinstance(body, list) and any(b.get("type") == "tool_result" for b in body):
                for m in opened:
                    m["refused"] |= len(m["ids"]) == 1 and "PreToolUse" in str(body)[:200] and "hook error" in str(body)[:200]
            else:  # a new prompt: the turn is over
                rows += opened
                opened = []
    rows += opened
called = [m for m in rows if m["call"]]
print("group\tmessages\ta line in time")
for name, group in (
    ("the turn ended with no call", [m for m in rows if not m["call"]]),
    ("told", [m for m in called if m["told"]]),
    ("not told, the call refused", [m for m in called if not m["told"] and m["refused"]]),
    ("not told, other", [m for m in called if not m["told"] and not m["refused"]]),
):
    print(name, len(group), sum(m["text"] for m in group), sep="\t")
    if show:
        print(*(f"  {m['at']} {'line' if m['text'] else '-'}" for m in group), sep="\n")
