# The assert messages the format step refused between two times, and how many were words alone. Usage: python3 -I count.py <from> <to>
import glob
import json
import os
import re
import sys

since, until = sys.argv[1], sys.argv[2]
NAMED = re.compile(r"(rust/[\w/.-]+\.rs):(\d+): (assert(?:_eq|_ne)?)! message (.*)")


def words_alone(message):
    return message[0] == '"' and message[-1] == '"' and "{" not in message.replace("{{", "")


runs = {}
for path in glob.glob(os.path.expanduser("~/.claude/projects/**/*.jsonl"), recursive=True):
    for line in open(path, errors="replace"):
        if "stands on a line of its own, a line that runs" not in line or '"tool_result"' not in line:
            continue
        try:
            said = json.loads(line)
        except ValueError:
            continue
        at = said.get("timestamp", "")
        blocks = said["message"]["content"]
        if not since <= at < until or not isinstance(blocks, list):
            continue
        for block in blocks:
            body = block.get("content") or "" if block.get("type") == "tool_result" else ""
            text = body if isinstance(body, str) else "".join(b.get("text", "") for b in body)
            if "rust-checks: an assert" in text:
                hits = [m.groups() for m in map(NAMED.search, text.split("\n")) if m]
                if hits:
                    runs[(path, at)] = [(f, mac, msg.strip()) for f, _, mac, msg in hits]
each = {(path, *hit) for (path, _), hits in runs.items() for hit in hits}
alone = sum(words_alone(h[3]) for h in each)
plain_assert = sum(h[2] == "assert" and not words_alone(h[3]) for h in each)
print(f"runs refused: {len(runs)}")
print(f"  every message words alone: {sum(all(words_alone(h[2]) for h in v) for v in runs.values())}")
print(f"  every message words alone or an assert!'s: {sum(all(words_alone(h[2]) or h[1] == 'assert' for h in v) for v in runs.values())}")
print(f"messages: {len(each)}; words alone: {alone}; a value in an assert!: {plain_assert}; in an assert_eq! or assert_ne!: {len(each) - alone - plain_assert}")
