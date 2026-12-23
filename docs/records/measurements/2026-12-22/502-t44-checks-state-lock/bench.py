# times one PostToolUse of a Bash call under a plan hold: python3 -I bench.py <guard> <state> <n callers> <held|other|change> [split]
# `other`: each caller in a tree of its own, one of them the held one; `change`: each call's end drops a snapshot, so it saves
import json, os, shutil, subprocess, sys, time

guard, state, n, kind = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
W = '/tmp/502-t44-bench/w' + str(os.getpid())
shutil.rmtree(W, ignore_errors=True)
os.makedirs(W + '/home')
c = W + '/clone'
E = dict(os.environ, HOME=W + '/home', GIT_CONFIG_GLOBAL='/dev/null')
g = lambda *a: subprocess.run(['git', '-C', c, *a], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=E)
os.makedirs(c + '/specs/999-x')
PLAN = '# p\n\n## T01 x\n\nbody long enough to hold\n\n## T02 y\n\nother\n'
open(c + '/specs/999-x/plan.md', 'w').write(PLAN)
g('init', '-q'); g('add', '-A'); g('-c', 'user.name=a', '-c', 'user.email=a@b', 'commit', '-qm', 'x')
trees = []
for i in range(n):
    t = f'{W}/t{i}'; g('worktree', 'add', '-q', '--detach', t); trees.append(t)
d = {} if state == 'tiny' else json.load(open(state))
held = trees[0]
d['feature'] = '999-x'
hold = {'feature': '999-x', 'task': 'T01', 'blocks': [], 't': time.time(), 'state': 'running', 'aid': 'ag', 'root': held}
d['plan_holds'] = {'h': hold}
text = '## T01 x\n\nbody long enough to hold\n\n'
d['plan_snaps'] = {'tree:' + held: {'h': [text]}}
if kind == 'change':  # each call's own snapshot is dropped at its end, which saves the state
    for i in range(n):
        d['plan_snaps'][f'c{i}'] = {'h': [text]}
if len(sys.argv) > 5:  # the build after 502 T44: the holds in a file of their own
    h = {k: d.pop(k) for k in ('plan_holds', 'plan_snaps')}
    json.dump(h, open(c + '/.git/plan-holds.json', 'w'), indent=1, sort_keys=True)
json.dump(d, open(c + '/.git/checks-open.json', 'w'), indent=1, sort_keys=True)
import threading
tot = [0.0] * n
def one(i):
    p = json.dumps({'hook_event_name': 'PostToolUse', 'tool_name': 'Bash', 'cwd': trees[0 if kind == 'held' else i], 'tool_use_id': f'c{i}',
                    'session_id': 's', 'tool_input': {'command': 'true'}, 'tool_response': {'stdout': ''}})
    t = time.perf_counter()
    r = subprocess.run([guard, 'PostToolUse'], input=p.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=E, cwd=trees[i])
    tot[i] = time.perf_counter() - t
    if r.returncode: print('exit', r.returncode, r.stderr[:300])
out = []
for _ in range(1 if kind == 'change' else 5):
    T = [threading.Thread(target=one, args=(i,)) for i in range(n)]
    [t.start() for t in T]; [t.join() for t in T]
    out += tot
v = sorted(out)
print(f'{state.rsplit("/", 1)[-1]} {kind} callers={n}: calls {len(v)}, ms min {v[0]*1000:.0f} median {v[len(v)//2]*1000:.0f} max {v[-1]*1000:.0f}')
shutil.rmtree(W, ignore_errors=True)
