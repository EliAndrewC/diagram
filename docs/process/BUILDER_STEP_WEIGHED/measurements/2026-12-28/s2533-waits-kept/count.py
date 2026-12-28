# How the builders waited on their checks: each Bash call of a target `common.md` tells them to wait on, by whether it was asked as
# `timeout <n> make`, and how many the harness moved to the background or the builder sent there itself.
# Run: python3 -I count.py <since, ISO UTC> <until, ISO UTC>
import glob, json, os, re, sys

since, until = sys.argv[1:3]
TARGET = re.compile(r"\bmake (?:-\S+ )*(builder-checks|crate-checks|rust-test|decide|plan-delta|guard-messages|builder-done)\b")
AS_TOLD = re.compile(r"\btimeout (?:-\S+ )*\d+s? make (?:-\S+ )*(?:builder-checks|crate-checks|rust-test|decide|plan-delta|guard-messages|builder-done)\b")
rows = {True: [0, 0, 0], False: [0, 0, 0]}
who = {True: set(), False: set()}
builders = 0
for path in glob.glob(os.path.expanduser("~/.claude/projects/*worktrees-*/*.jsonl")):
    if os.path.getmtime(path) < __import__("datetime").datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp():
        continue
    with open(path, errors="replace") as f:
        head = "".join(line for _, line in zip(range(12), f))
        if "BUILDER-BRIEF " not in head:
            continue
        builders += 1
        f.seek(0)
        asked = {}
        for line in f:
            if '"Bash"' not in line and "tool_result" not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            at = row.get("timestamp", "")
            content = (row.get("message") or {}).get("content")
            if not isinstance(content, list) or not since <= at < until:
                continue
            for part in content:
                if part.get("type") == "tool_use" and part.get("name") == "Bash":
                    command = part["input"].get("command", "")
                    if TARGET.search(command):
                        told = bool(AS_TOLD.search(command))
                        asked[part["id"]] = told
                        rows[told][0] += 1
                        who[told].add(path)
                        rows[told][1] += bool(part["input"].get("run_in_background"))
                elif part.get("type") == "tool_result" and part.get("tool_use_id") in asked:
                    if "moved to the background" in json.dumps(part.get("content"))[-2500:]:
                        rows[asked[part["tool_use_id"]]][2] += 1
print(f"{builders} builders' transcripts, {since} to {until}")
for told, name in ((True, "as timeout <n> make"), (False, "any other way")):
    calls, sent, moved = rows[told]
    print(f"{name}: {calls} calls of {len(who[told])} builders, {sent} sent to the background by the builder, {moved} moved there by the harness")
