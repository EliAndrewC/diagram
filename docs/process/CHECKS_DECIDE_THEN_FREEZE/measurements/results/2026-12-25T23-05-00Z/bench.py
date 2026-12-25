# usage: python3 -I bench.py <old l7r-guard> <new l7r-guard> <a copy of checks-open.json> <rounds> <scratch dir>
# Each build has its own scratch clone with a copy of the live state, one page and its bundle. A round runs old, new, old again by turns:
# one quote-check dispatch, launch and return through the hook's own guards, then six launches at once; last the new build on
# an empty state, which is what the hook costs without one. The new build's first
# save, which files the old state's lists page by page, is timed apart.
import json, os, shutil, statistics, subprocess, sys, time

old, new, state, rounds, scratch = sys.argv[1:6]
GUARD = {"dispatch": "check-bundle-hooks", "launched": "checks-hooks", "returned": "checks-hooks"}
EVENT = {"dispatch": "PreToolUse", "launched": "PostToolUse", "returned": "SubagentStop"}
PAGE = "0578-x.html"


def world(name, empty=False):
    root = os.path.join(scratch, name)
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(root + "/research/questions")
    subprocess.run(["git", "init", "-q", root], check=True)
    if not empty:
        shutil.copy(state, root + "/.git/checks-open.json")
    open(root + "/research/questions/" + PAGE, "w").write("<p>One fact.</p>")
    open(root + "/MANIFEST.md", "w").write("unit: quote-check:0578.drawing#bath abc\nowed: quote-check:0578#bath - new\n")
    return root


def call(binary, root, mode, tid):
    say = {"cwd": root, "hook_event_name": EVENT[mode], "session_id": "s", "tool_name": "Agent", "tool_use_id": tid}
    say["tool_input"] = {"subagent_type": "quote-check", "prompt": f'Read {root}/MANIFEST.md FREEZE_OK="a timing run" ARBITER_OK="a timing run"'}
    if mode == "launched":
        say["tool_response"] = {"status": "async_launched", "agentId": "ag" + tid}
    if mode == "returned":
        say.update(agent_id="ag" + tid, agent_type="quote-check", last_assistant_message="all HOLD")
        say.pop("tool_name")
    env = dict(os.environ, HOME=scratch, CLONE_MAIN=root, CLAUDE_PROJECT_DIR=root)
    return subprocess.Popen([binary, "--only", GUARD[mode], EVENT[mode]], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env, cwd=root), json.dumps(say).encode()


def timed(calls):
    t = time.monotonic()
    for p, text in calls:
        p.stdin.write(text)
        p.stdin.close()
    for p, _ in calls:
        p.wait()
    return time.monotonic() - t


def row(root, tid):
    d = json.load(open(root + "/.git/checks-open.json"))["dispatches"]
    return d.get(tid, {}).get("state")


sides = [("old", old, world("old")), ("new", new, world("new")), ("old again", old, None), ("new, empty", new, world("empty", True))]
sides[2] = ("old again", old, sides[0][2])
print("first save, new: %.2f s" % timed([call(new, sides[1][2], "dispatch", "first")]), row(sides[1][2], "first"))
took = {}
for n in range(int(rounds)):
    for name, binary, root in sides:
        tid = f"{name.replace(' ', '')}{n}"
        for mode in ("dispatch", "launched", "returned"):
            took.setdefault((mode, name), []).append(timed([call(binary, root, mode, tid)]))
        assert row(root, tid) == "returned", (name, row(root, tid))
        many = [f"{tid}-{i}" for i in range(6)]
        for t in many:
            timed([call(binary, root, "dispatch", t)])
        took.setdefault(("6 launches at once", name), []).append(timed([call(binary, root, "launched", t) for t in many]))
        assert row(root, many[5]) == "running", name
for (mode, name), v in sorted(took.items()):
    print(f"{mode:20} {name:10} med {statistics.median(v) * 1000:6.0f} max {max(v) * 1000:6.0f} ms (n {len(v)})")
for name, _, root in sides[:2]:
    print(name, "state", os.path.getsize(root + "/.git/checks-open.json"), "bytes")
print("load", open("/proc/loadavg").read().strip())
