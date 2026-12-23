"""468 T107's before and after figures (468 T115, lane-125 review f181; 468 T120, lane-126 review f185): every Stop,
UserPromptSubmit and PreToolUse hook output the coordinating session's transcript shows in a window - each guard's firings,
bytes (UTF-8 of the text the model is shown) and the Stop blocks that carry it - and the blocked turns themselves, ONE per
Stop blocking entry (each a whole extra turn), with the set of guards each block carries. Run:
python3 -I measure.py <transcript.jsonl> <from-utc> <to-utc>, the times as the transcript writes them (2026-12-03T10:58).
Read only.

Why one block per entry: lane-125's first copy of this script (fix-up cf33350b47, never landed) added a block to every guard
whose text rode in it, so one block carrying pool-idle and finished-run counted twice and the column summed to 189 where the
transcript held 77 blocks (lane-126 review f185, 468 T120)."""

import collections
import json
import re
import sys

# a guard's text opens with its name; a line that opens no guard's text is the one before it continued
HEADS = [
    ("owed", re.compile(r"^(OWED, OPEN|owed:)")),
    ("pool-idle", re.compile(r"^pool-idle:")),
    ("clone-sync mid-task", re.compile(r"^clone-sync: .*mid-task")),
    ("clone-sync other", re.compile(r"^clone-sync:")),
    ("lane", re.compile(r"^lane:")),
    ("wake notice", re.compile(r"^WAKE NOTICE")),
    ("finished-run", re.compile(r"^finished-run:")),
]


def texts(a):
    """The hook's text(s) the model is shown, and whether it blocked."""
    t = a.get("type")
    if t == "hook_blocking_error":
        b = a.get("blockingError")
        return [b.get("blockingError", "") if isinstance(b, dict) else str(b)], True
    if t == "hook_success" and a.get("hookEvent") in ("Stop", "UserPromptSubmit"):
        return [a.get("content") or ""], False
    if t == "hook_additional_context":
        c = a.get("content")
        return (c if isinstance(c, list) else [str(c)]), False
    return [], False


def segments(text):
    out, key = [], None
    for line in text.split("\n"):
        head = next((k for k, p in HEADS if p.search(line)), None)
        if head or key is None:
            key = head or "other"
            out.append([key, ""])
        out[-1][1] += line + "\n"
    return out


def main(path, lo, hi):
    n, size, rides = collections.Counter(), collections.Counter(), collections.Counter()
    blocks, block_bytes, sets = 0, 0, collections.Counter()
    first = last = None
    with open(path, encoding="utf-8") as f:
        for line in f:
            if '"attachment"' not in line:
                continue
            d = json.loads(line)
            ts = d.get("timestamp", "")
            if not (lo <= ts < hi):
                continue
            got, blocked = texts(d.get("attachment") or {})
            carried = set()
            for text in got:
                for key, seg in segments(text.strip()):
                    if not seg.strip():
                        continue
                    n[key] += 1
                    size[key] += len(seg.encode("utf-8"))
                    carried.add(key)
            if blocked:
                blocks += 1
                block_bytes += sum(len(t.strip().encode("utf-8")) for t in got)
                rides.update(carried)
                sets[" + ".join(sorted(carried))] += 1
            if got:
                first, last = first or ts, ts
    print(f"window {lo}Z to {hi}Z, {path.rsplit('/', 1)[-1]} (hook output seen {first} to {last})")
    print("| output | firings | bytes | bytes a firing | Stop blocks carrying it |")
    print("|---|---:|---:|---:|---:|")
    for key, _ in HEADS + [("other", None)]:
        if n[key]:
            print(f"| {key} | {n[key]} | {size[key]:,} | {size[key] // n[key]:,} | {rides[key]} |")
    print(f"| all | {sum(n.values())} | {sum(size.values()):,} | | |")
    print(f"blocked turns (one per Stop blocking entry): {blocks}, {block_bytes:,} bytes")
    for s, k in sets.most_common():
        print(f"  {k} carrying {s}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
