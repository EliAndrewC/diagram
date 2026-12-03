"""468 T116: the owed reminders' firings and bytes in the coordinating session's transcript, per window.

python3 -I replay.py <transcript.jsonl> <lo-utc> <hi-utc> [--list]
Counts, for main-session records (isSidechain false) with lo <= timestamp < hi:
  prompts   - l7r-hook UserPromptSubmit hook_success attachments (every prompt and task notification the hook saw)
  notes     - those carrying the owed note: old 'OWED, OPEN - ...' (pre-T106), new 'owed: N open, none due' or 'OWED, DUE - ...'
  holds     - Stop hook summaries whose l7r-hook Stop error carries the owed hold: old 'OWED, STILL OPEN:', new 'OWED, DUE:'
  alone     - holds whose l7r-hook Stop text is the owed hold and nothing else (the hold alone cost the extra turn)
Bytes are the owed block's UTF-8 bytes as the session reads it (header, item lines and tail, one newline each)."""
import json, re, sys

NOTE = re.compile(r"(OWED, OPEN - [^\n]*\n(?:  [^\n]*(?:\n|$))*|OWED, DUE - [^\n]*\n(?:  [^\n]*(?:\n|$))*|owed: \d+ open, none due - `make owed`)")
HOLD = re.compile(r"(OWED, (?:STILL OPEN|DUE):\n(?:  [^\n]*\n)*Do each[^\n]*\nOne [^\n]*`make owed` lists them\.)")


def b(s):
    s = s if s.endswith("\n") else s + "\n"
    return len(s.encode())


def main():
    path, lo, hi = sys.argv[1:4]
    listing = "--list" in sys.argv
    out = dict(prompts=0, notes_old=0, notes_new_count=0, notes_new_due=0, note_bytes_old=0, note_bytes_new=0,
               holds_old=0, holds_new=0, alone=0, hold_bytes=0, stop_summaries=0)
    for line in open(path, encoding="utf-8"):
        if '"timestamp":"' + lo[:10] not in line and '"timestamp":"' + hi[:10] not in line:
            continue
        r = json.loads(line)
        ts = r.get("timestamp") or ""
        if not (lo <= ts < hi) or r.get("isSidechain"):
            continue
        a = r.get("attachment") or {}
        if a.get("type") == "hook_success" and a.get("hookEvent") == "UserPromptSubmit" and "l7r-hook" in (a.get("command") or ""):
            out["prompts"] += 1
            m = NOTE.search(a.get("stdout") or a.get("content") or "")
            if m:
                t = m.group(1)
                if t.startswith("OWED, OPEN"):
                    out["notes_old"] += 1; out["note_bytes_old"] += b(t)
                else:
                    out["notes_new_due" if t.startswith("OWED, DUE") else "notes_new_count"] += 1
                    out["note_bytes_new"] += b(t)
                if listing:
                    print("note", ts, b(t), t[:70].replace("\n", " "))
        if r.get("type") == "system" and r.get("subtype") == "stop_hook_summary":
            out["stop_summaries"] += 1
            for err in r.get("hookErrors") or []:
                if "l7r-hook Stop]" not in err:
                    continue
                m = HOLD.search(err)
                if not m:
                    continue
                t = m.group(1)
                out["holds_old" if "STILL OPEN" in t else "holds_new"] += 1
                out["hold_bytes"] += b(t)
                rest = err.split("]: ", 1)[1].replace(t, "").strip()
                if not rest:
                    out["alone"] += 1
                if listing:
                    print("hold", ts, b(t), "alone" if not rest else "with: " + rest[:60].replace("\n", " "))
    print(json.dumps({"window": [lo, hi], **out}))


main()
