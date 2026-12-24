#!/usr/bin/env bash
# take-tip.sh [--owed] <tip> - THE COORDINATOR'S TREE TAKES A TIP, ITS UNCOMMITTED WORK KEPT (feature 461 T30, plan D11): the one step
# of the retired `land-alone.sh` (451 T88, its step 7) the coordinator's tree still needs, because it takes main after every lane push
# while its plan.md, tasks.md, plan-review.json and review ledger hold uncommitted text - where `git pull` stops ("Your local changes
# would be overwritten"). `scripts/sync-with-main.sh sync-in` runs it in place of the pull where `--owed` names a file: a sectioned
# file (`specs/<feature>/plan.md`, `tasks.md`, `plan-review.json`, a month file of `docs/records/review-ledger/`) the tree holds edited that the tip changed.
#
# The take: HEAD moved to the tip (or, the tree holding commits the tip lacks, to a merge of the two built without touching its files);
# each changed file the tree holds no work in written from the tip, or removed with the directories that empties; each one it does merged three ways with its uncommitted edit kept
# on top - git's line merge, each hunk both sides only added to taken whole where one side's lines hold the other's; an append-only
# `.jsonl` keeps both sides' lines; a sectioned file whose line merge conflicts merged piece by piece: a section, a task's line, a
# verdict, a ledger row keyed by its pass (the tip's row kept where both answer one), each archive mark a piece of its own (451 T105:
# the three shapes the take gave up on, 2026-11-21; 451 T202: a piece the tree changed only in its blank lines is no change of its
# own). Only a piece both changed otherwise conflicts, every conflict named at once, and a conflict moves nothing.
# The pulls' rules hold here too (464 T135): commits conflicting only in features' archive/index.json and INDEX.md (two ticks' parts
# numbered alike) are merged in a scratch sparse worktree and finished by `l7r-gate land --merge-archive` (464 T133), and an uncommitted
# tasks.md whose line merge conflicts goes to the `tasks` driver sync-in names (461 T240) before the piece merge.
#
# `--owed <tip>` prints each such file, one a line (nothing: a plain pull serves). Exit 0 taken (or owed read); 1 nothing moved, or
# a file written while it took conflicts (named, HEAD at the tip, that file as it was); 2 not a git checkout.
# Its tests: the land crate's `take_tip` module (rust/gate/crates/land_run/src/take_tip.rs), and sync-in's case in
# tests/hooks/test-sync-with-main.sh.
set -u
ROOT=$(git rev-parse --show-toplevel) || exit 2
if [ "${1:-}" = "--owed" ]; then MODE=owed; shift; else MODE=take; fi
TIP=${1:?usage: take-tip.sh [--owed] <tip>}

read -r -d '' PYLIB <<'PY'
import json, os, re, shutil, subprocess, sys, tempfile
# a feature's sectioned files, by their names in it (`in_features` below): merged piece by piece where the line merge conflicts
SECTIONED = re.compile(r'(plan\.md|plan/[^/]+\.md|tasks\.md|tasks/[^/]+\.md|plan-review\.json)$')
# the review ledger's month files (484 T04), merged at the take by line (451 T105): the tree's `make ledger-owed` rows and the tip's beside them
LEDGER = (re.compile(r'docs/records/review-ledger/[0-9]{4}-[0-9]{2}(-[0-9]+)?\.md$'), 'review-ledger.md')
# a feature's archive - its index, its note (464 T133) and a part (465 T06) - and its flat done files (465 T13): a merge of commits
# conflicting only here is finished by the archive's rule and the done files' beside it
ARCHIVE = re.compile(r'(archive/.+|tasks-done\.md|plan-done\.md)$')
HEADING = re.compile(r'#{2,4}\s')
# the line a tick leaves where a landed task's section was (`plan/sections.rs`'s ARCHIVE_MARK, feature 375 FR-044): a piece of its
# own, never the tail of the section before it, which the tree may be editing (451 T105, T113's landing)
MARKER = '<!-- plan-archive: '
OWN = re.compile(r'#{2,4}\s+(T\d+[a-z]?)\b')
TASK = re.compile(r'(\s*)- \[[ xX]\] (T\d+[a-z]?)\b')

def git(root, *a, inp=None, ok=(0,), env=None):
    r = subprocess.run(['git', '-C', root, *a], capture_output=True, input=inp, env=env)
    if r.returncode not in ok:
        sys.exit(f"take-tip: git {' '.join(a)}: {r.stderr.decode(errors='replace').strip()}")
    return r

def dirty_of(root):
    recs, out, i = git(root, 'status', '--porcelain=v1', '-z', '-uall').stdout.decode().split('\0'), set(), 0
    while i < len(recs):
        r, i = recs[i], i + 1
        if len(r) > 3:
            out.add(r[3:])
            i += r[0] in 'RC'
    return out

def row_key(line):
    # a measured ledger row's pass: its check and its cost cells, as `settle::unanswered` answers a pass by them (feature 371)
    cells = [' '.join(c.split()) for c in line.strip()[1:-1].split('|')] if line.strip().startswith('|') else []
    return f'row:{cells[1]}|{cells[8]}|{cells[9]}' if len(cells) == 10 else None

def units(name, text):
    # [(key, text)]: plan.md cut at each heading - one opening with a task id is that task's (`task:T<n>`, plan_text.rs's rule) - and
    # at each archive marker; tasks.md at each task line with the lines indented under it; the ledger at each line, a measured row
    # keyed by its pass; any other piece keyed by its heading or line, counted where repeated
    out, seen, lines = [], {}, text.splitlines(keepends=True)
    def add(key, body):
        if not key.startswith('task:'):
            seen[key] = seen.get(key, 0) + 1
            key = f'{key}#{seen[key]}'
        out.append((key, body))
    if name == LEDGER[1]:
        for l in lines:
            add(row_key(l) or l.rstrip('\n'), l)
        return out
    if name == 'plan.md':
        key, body = 'preamble', []
        for l in lines:
            if HEADING.match(l) or l.startswith(MARKER):
                add(key, ''.join(body))
                m = OWN.match(l)
                key, body = ('task:' + m.group(1)) if m else l.strip(), []
            body.append(l)
        add(key, ''.join(body))
        return out
    i = 0
    while i < len(lines):
        m, j = TASK.match(lines[i]), i + 1
        while m and j < len(lines) and lines[j].strip() and lines[j].startswith((m.group(1) + ' ', m.group(1) + '\t')):
            j += 1
        add('task:' + m.group(2) if m else lines[i], ''.join(lines[i:j]))
        i = j
    return out

def join(us):
    last = len(us) - 1
    return ''.join(b if not b or b.endswith('\n') or k == last else b + '\n' for k, (_, b) in enumerate(us))

def grouped(us):
    out = {}
    for k, b in us:
        out[k] = join([('', out[k]), ('', b)]) if k in out else b
    return list(out.items())

def anchor(out, ours, key, past=()):
    # where `key` goes in `out`: after the piece `ours` puts nearest before it, and after the pieces `past` names that follow it (the
    # tip's own new pieces there - an archived section's markers - go before the tree's)
    first = next((i for i, (k, _) in enumerate(ours) if k == key), 0)
    for k, _ in reversed(ours[:first]):
        if not k.rsplit('#', 1)[0].strip():  # a blank line, repeated everywhere, places nothing
            continue
        at = [i for i, (o, _) in enumerate(out) if o == k]
        if at:
            i = at[-1] + 1
            while i < len(out) and out[i][0] in past:
                i += 1
            return i
    return 0

def piece_name(key):
    # a conflicting piece as its file names it: a task's section or line, a ledger row's pass, a heading or line
    if key.startswith('task:'):
        return f"{key[5:]}'s section, changed otherwise on both sides"
    if key.startswith('verdict:'):
        return f"the verdict {key[8:]!r}, changed otherwise on both sides"
    if key.startswith('row:'):
        return f"the ledger row of the pass {key[4:].rsplit('#', 1)[0]!r}, changed otherwise on both sides"
    return f"the piece {key.rsplit('#', 1)[0][:80]!r}, changed otherwise on both sides"

def dump(v):
    return json.dumps(v, indent=1, ensure_ascii=False) + '\n'

def merge3(base, ours, theirs, hunks=True, union=False):
    # git's line merge of three texts, and (`hunks`) of each hunk it leaves where both sides only added lines, the side whose added
    # lines hold the other's in order (the same lines written on both sides, one side's with more: 451 T105) - or, `union` (an
    # append-only `.jsonl` log: the arbiter's, 451 T202), both sides' lines, the tree's first and the tip's it does not hold after;
    # None while any is more
    with tempfile.TemporaryDirectory() as d:
        tmp = [os.path.join(d, k) for k in ('ours', 'base', 'theirs')]
        for t, x in zip(tmp, (ours, base, theirs)):
            open(t, 'wb').write(x)
        r = subprocess.run(['git', 'merge-file', '-p', '--diff3', '--marker-size=31', *tmp], capture_output=True)
    if r.returncode == 0:
        return r.stdout
    if not hunks:
        return None
    if r.returncode < 0 or r.returncode > 127:
        sys.exit(f"take-tip: git merge-file: {r.stderr.decode(errors='replace').strip()}")
    out, part, hunk = [], None, {}
    for l in r.stdout.splitlines(keepends=True):
        mark = l[:32]
        if part is None and mark == b'<' * 31 + b' ':
            part, hunk = 'ours', {'ours': [], 'base': [], 'theirs': []}
        elif part == 'ours' and mark == b'|' * 31 + b' ':
            part = 'base'
        elif part in ('ours', 'base') and l.rstrip(b'\r\n') == b'=' * 31:
            part = 'theirs'
        elif part == 'theirs' and mark == b'>' * 31 + b' ':
            o, t = hunk['ours'], hunk['theirs']
            if hunk['base'] or not (union or holds(o, t) or holds(t, o)):
                return None
            out += o + [x for x in t if x not in o] if union else o if holds(o, t) else t
            part = None
        elif part:
            hunk[part].append(l)
        else:
            out.append(l)
    return b''.join(out)

def unblank(text):
    # a piece's lines but its blank ones
    return [l for l in text.splitlines() if l.strip()]

def holds(big, small):
    # `small`'s lines in `big`, in their order
    it = iter(big)
    return all(any(x == y for y in it) for x in small)

def merge_pieces(name, base, ours, theirs):
    # a three-way merge piece by piece: each piece the tree changed put on the tip's; a piece both changed, merged by line (merge3);
    # (text, None), or (None, the piece's key) where the tip changed a piece the tree changed otherwise
    if name == 'plan-review.json':
        return merge_review(*(json.loads(x) if x.strip() else {} for x in (base, ours, theirs)))
    b, o, t = (dict(grouped(units(name, x))) for x in (base, ours, theirs))
    out, olist = list(t.items()), list(o.items())
    past = {k for k in t if k not in b and k not in o}
    for k, v in olist:
        # a piece the tree changed only in its blank lines is no change of the tree's (451 T202: the blank line the tree put after
        # an archive mark the tick then rewrote gave up the take twice on 2026-11-23, T187+T191's and T184+T196's)
        if b.get(k) == v or t.get(k) == v or (k in b and unblank(b[k]) == unblank(v)):
            continue
        if k in b and k not in t:
            return None, k  # the tip archived or removed a piece the tree changed
        if k in t and t[k] != b.get(k):
            if name == LEDGER[1] and k not in b and k.startswith('row:'):
                continue  # one pass answered on both sides: the tip's row answers it, the tree's is dropped
            v = merge3(*(x.encode() for x in (b.get(k, ''), v, t[k])))
            if v is None:
                return None, k
            v = v.decode()
        at = [i for i, (key, _) in enumerate(out) if key == k]
        if at:
            out[at[0]] = (k, v)
        else:
            out.insert(anchor(out, olist, k, past), (k, v))
    for k in b:
        if k not in o and k in t:
            if t[k] != b[k]:
                return None, k
            out = [u for u in out if u[0] != k]
    return join(out), None

def merge_review(b, o, t):
    out = dict(t)
    for k in dict.fromkeys([*b, *o]):
        if k == 'block_reviews':
            out[k] = list(t.get(k, [])) + [r for r in o.get(k, []) if r not in b.get(k, []) and r not in t.get(k, [])]
        elif k in ('blocks', 'tasks'):
            bp, op, tp = b.get(k, {}), o.get(k, {}), dict(t.get(k, {}))
            for kk in dict.fromkeys([*bp, *op]):
                if op.get(kk) == bp.get(kk):
                    continue
                if tp.get(kk) not in (bp.get(kk), op.get(kk)):
                    return None, f'verdict:{k}:{kk}'
                if kk in op:
                    tp[kk] = op[kk]
                else:
                    tp.pop(kk, None)
            out[k] = tp
        elif o.get(k) != b.get(k):
            if t.get(k) not in (b.get(k), o.get(k)):
                return None, f'verdict:{k}'
            out[k] = o[k]
    return dump(out), None

def in_features(root, paths):
    # {a path: (its feature's directory, the file in it)} for each of `paths` in a feature, asked of the one lookup in either layout (498
    # T05): `l7r-gate find --paths` reads the words alone, so a path no checkout holds is answered; the tree's own gate, run as it stands
    asked = [p for p in paths if p.startswith('specs/')]
    if not asked:
        return {}
    gate = os.path.join(root, 'scripts', 'gates', 'l7r-gate.sh')
    r = subprocess.run(['bash', gate, 'find', '--paths'], cwd=root, input=''.join(p + '\n' for p in asked).encode(),
                       capture_output=True, env=dict(os.environ, L7R_GATE_STALE_OK='1'))
    if r.returncode:
        sys.exit(r.stderr.decode(errors='replace') + 'take-tip: nothing moved: l7r-gate find --paths failed (above), so which files are a feature\'s is unknown')
    rows = (line.split('\t') for line in r.stdout.decode().splitlines())
    return {f'{d}/{f}': (d, f) for _, d, f in rows}

def archive_merge(root, old, tip, msg, conflicted):
    # THE ARCHIVE'S MERGE RULE (464 T133, here by 464 T135): where the commits conflict only in features' archives and flat done
    # files (ARCHIVE) - two ticks' parts numbered alike (2026-11-30, merge 2901fef6cb), two ticks at a done file's end (465 T13) - the merge is made in a scratch worktree of the
    # repository, sparse to those features (the merge's drivers passed on as the take's environment holds them), and finished there by
    # `l7r-gate land --merge-archive`, the rule sync-in's pull runs after a stop: main's parts kept, the tree's renumbered after
    # them, both indexes in one. The merge's sha, or None where any other path conflicts, the tree has no gate, or the rule refuses.
    # A scratch worktree, not a merge driver: the rule renames a part (git mv), which a driver cannot; the tree itself is never
    # touched, so a refusal moves nothing.
    gate = os.path.join(root, 'scripts', 'gates', 'l7r-gate.sh')
    if not conflicted or not os.access(gate, os.X_OK):
        return None
    feats = in_features(root, conflicted)
    if not all(p in feats and ARCHIVE.match(feats[p][1]) for p in conflicted):
        return None
    # the common directory is the layout resolver's (463 T072, plan D2): `l7r-gate layout common`, asked in the tree
    r = subprocess.run(['bash', gate, 'layout', 'common'], cwd=root, capture_output=True)
    common = r.stdout.decode().strip()
    if r.returncode or not common:
        sys.stderr.write(r.stderr.decode(errors='replace'))
        return None
    at = tempfile.mkdtemp(prefix='take-tip-', dir=common)
    # sparse by the environment's config and the worktree's own pattern file, never `git sparse-checkout set`, which turns on
    # extensions.worktreeConfig in the repository's shared config for good
    env, n = dict(os.environ), int(os.environ.get('GIT_CONFIG_COUNT', '0') or 0)
    for i, (k, v) in enumerate((('core.sparseCheckout', 'true'), ('core.sparseCheckoutCone', 'true')), n):
        env[f'GIT_CONFIG_KEY_{i}'], env[f'GIT_CONFIG_VALUE_{i}'] = k, v
    env['GIT_CONFIG_COUNT'], env['L7R_GATE_STALE_OK'] = str(n + 2), '1'
    try:
        git(root, 'worktree', 'add', '-q', '--no-checkout', '--detach', at, old)
        info = os.path.join(git(at, 'rev-parse', '--absolute-git-dir').stdout.decode().strip(), 'info')
        os.makedirs(info, exist_ok=True)
        dirs = sorted({feats[p][0] for p in conflicted})
        # each directory above them with its own files alone, as cone mode words it: specs, and the new layout's folders
        above = sorted({'/'.join(d.split('/')[:n]) for d in dirs for n in range(1, d.count('/') + 1)})
        cone = ''.join(f'/{d}/\n!/{d}/*/\n' for d in above) + ''.join(f'/{d}/\n' for d in dirs)
        open(os.path.join(info, 'sparse-checkout'), 'w').write('/*\n!/*/\n' + cone)
        git(at, 'read-tree', '-mu', 'HEAD', env=env)
        if git(at, 'merge', '-q', '--no-ff', '--no-edit', '-m', msg, tip, ok=(0, 1), env=env).returncode:
            r = subprocess.run(['bash', gate, 'land', '--merge-archive'], cwd=at, capture_output=True, env=env)
            sys.stderr.write(r.stderr.decode(errors='replace'))
            if r.returncode:
                return None
        return git(at, 'rev-parse', 'HEAD').stdout.decode().strip()
    finally:
        git(root, 'worktree', 'remove', '--force', at, ok=(0, 128))
        shutil.rmtree(at, ignore_errors=True)
        git(root, 'worktree', 'prune', ok=(0, 128))

def driven(root, path, base, ours, theirs):
    # a tasks.md by the pulls' `tasks` driver (461 T240; 464 T135), where sync-in names it (merge.tasks.driver, passed on the take's
    # environment, never the tree's config): the carry's rules - a block one side ticked over the other's edited one taken from the
    # tick, both sides' filed blocks kept - before the piece merge; None where no driver is named or it does not settle the file
    cmd = subprocess.run(['git', '-C', root, 'config', '--get', 'merge.tasks.driver'], capture_output=True).stdout.decode().strip()
    if not cmd:
        return None
    with tempfile.TemporaryDirectory() as d:
        o, a, b = (os.path.join(d, k) for k in ('base', 'ours', 'theirs'))
        for t, x in ((o, base), (a, ours), (b, theirs)):
            open(t, 'wb').write(x)
        q = lambda x: "'" + x.replace("'", "'\\''") + "'"
        line = cmd.replace('%O', q(o)).replace('%A', q(a)).replace('%B', q(b)).replace('%P', q(path))
        if subprocess.run(['sh', '-c', line], cwd=root, capture_output=True).returncode:
            return None
        return open(a, 'rb').read()

def take(root, tip):
    # the tip, or - the tree holding commits the tip lacks - a merge of the two, made without touching its working files
    old = git(root, 'rev-parse', 'HEAD').stdout.decode().strip()
    tip = git(root, 'rev-parse', '--verify', f'{tip}^{{commit}}').stdout.decode().strip()
    if git(root, 'merge-base', '--is-ancestor', tip, old, ok=(0, 1)).returncode == 0:
        print(f'take-tip: the tree already holds {tip[:10]}')
        return
    if git(root, 'merge-base', '--is-ancestor', old, tip, ok=(0, 1)).returncode == 0:
        new = tip
    else:
        msg = f'Merge {tip[:10]} into the tree (take-tip, 461 T30)'
        r = git(root, 'merge-tree', '--write-tree', '--name-only', old, tip, ok=(0, 1))
        if r.returncode:
            new = archive_merge(root, old, tip, msg, [p for p in r.stdout.decode().split('\n\n')[0].split('\n')[1:] if p])
            if new is None:
                # PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused
                sys.exit(f"take-tip: the tree's commits conflict with {tip[:10]} - nothing moved; commit or set aside the uncommitted work, then git -C {root} pull --no-rebase origin main")
        else:
            tree = r.stdout.decode().split('\n')[0]
            new = git(root, 'commit-tree', tree, '-p', old, '-p', tip, '-m', msg).stdout.decode().strip()
    changed = [p for p in git(root, 'diff', '--no-renames', '--name-only', '-z', old, new).stdout.decode().split('\0') if p]
    dirty = dirty_of(root)
    feats = in_features(root, [p for p in changed if p in dirty])
    show = lambda c, p: git(root, 'show', f'{c}:{p}', ok=(0, 128)).stdout
    here = lambda p: open(os.path.join(root, p), 'rb').read() if os.path.isfile(os.path.join(root, p)) else b''
    def sectioned(p):
        # the name `units` cuts a sectioned file by, or None
        m = SECTIONED.match(feats[p][1]) if p in feats else None
        # a rolled-over part of the plan (`plan/<n>.md`, 477 T238) is cut as plan.md is (477 T329), one of tasks.md (`tasks/<n>.md`)
        # as tasks.md is (477 T330)
        if m and '/' in m.group(1):
            return m.group(1).split('/')[0] + '.md'
        return m.group(1) if m else LEDGER[1] if LEDGER[0].match(p) else None
    def merged(p, ours):
        # (the merged bytes, None), or (None, what conflicts): git's line merge; a sectioned file whose line merge conflicts merged
        # piece by piece, its conflict named by the piece (a JSON or ledger hunk is never taken whole); any other, its pure-addition
        # hunks taken (merge3)
        base, theirs, name = show(old, p), show(new, p), sectioned(p)
        out = merge3(base, ours, theirs, name is None, p.endswith('.jsonl'))
        if out is not None:
            return out, None
        if name is None:
            return None, 'a hunk both changed otherwise'
        out = driven(root, p, base, ours, theirs) if name == 'tasks.md' else None
        if out is not None:
            return out, None
        text, key = merge_pieces(name, base.decode(), ours.decode(), theirs.decode())
        if text is None:
            return None, piece_name(key)
        return text.encode(), None
    # every merge first, so a conflict moves nothing, and every conflict named at once
    lost = {p for p in changed if git(root, 'cat-file', '-e', f'{new}:{p}', ok=(0, 1, 128)).returncode}
    held, conflicts = {}, []
    for p in changed:
        # a file the tree deleted and the tip deleted too is gone, no work to merge: merged, it came back empty (496 T30)
        if p in dirty and (p not in lost or os.path.lexists(os.path.join(root, p))):
            ours = here(p)
            out, why = merged(p, ours)
            held[p] = (ours, out)
            if why:
                conflicts.append(f"{p} - the tip's change and the tree's uncommitted edit conflict: {why}")
    if conflicts:
        sys.exit('take-tip: nothing moved: ' + '; '.join(conflicts))
    git(root, 'update-ref', '-m', f'take-tip: take {new[:10]}', 'HEAD', new, old)
    if changed:
        git(root, 'reset', '-q', '--', *changed)
    gone = [p for p in changed if p not in held and p in lost]
    for p in gone:
        if os.path.lexists(os.path.join(root, p)):
            os.remove(os.path.join(root, p))
    put = [p for p in changed if p not in held and p not in gone]
    if put:
        git(root, 'checkout-index', '-f', '--', *put)
    # the directories the gone files emptied go too, as git's own checkout does, after the tip's files are written into any of them: an
    # empty `rust/guard/shared/src` is a member with no Cargo.toml to the workspace's glob, and every build fails (496 T30)
    for p in gone:
        up = os.path.dirname(p)
        while up:
            try:
                os.rmdir(os.path.join(root, up))
            except FileNotFoundError:
                pass  # another gone file's walk took it
            except OSError:
                break  # it holds something
            up = os.path.dirname(up)
    for p, (ours, out) in held.items():
        if here(p) != ours:  # a builder wrote it since it was read: merged again from what it holds now
            out, why = merged(p, here(p))
            if why:
                sys.exit(f"take-tip: {p}, written while the tree took the tip, conflicts with the tip's change: {why} - the tree is at {new[:10]}, the file as it was")
        os.makedirs(os.path.dirname(os.path.join(root, p)) or root, exist_ok=True)
        t = os.path.join(root, p + '.take-tip')
        open(t, 'wb').write(out)
        os.replace(t, os.path.join(root, p))
    print(f"take-tip: {len(changed)} file(s) moved to {new[:10]}, {len(held)} of them merged with the tree's uncommitted edits")


def owed(root, tip):
    # would `git pull` of `tip` stop on a dirty sectioned file: one the tip changes since the merge base that the tree holds edited
    dirty = dirty_of(root)
    base = git(root, 'merge-base', 'HEAD', tip, ok=(0, 1)).stdout.decode().strip()
    if not base:
        return
    incoming = [p for p in git(root, 'diff', '--no-renames', '--name-only', '-z', base, tip).stdout.decode().split('\0') if p]
    incoming = [p for p in incoming if p in dirty]
    feats = in_features(root, incoming)
    for p in incoming:
        if (p in feats and SECTIONED.match(feats[p][1])) or LEDGER[0].match(p):
            print(p)

mode, args = sys.argv[1], sys.argv[2:]
if mode == 'owed':
    owed(*args)
else:
    take(*args)
PY
exec python3 -I -c "$PYLIB" "$MODE" "$ROOT" "$TIP"
