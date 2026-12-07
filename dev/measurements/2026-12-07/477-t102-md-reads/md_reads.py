#!/usr/bin/env python3
"""477 T102: which .md files the diagram project's sessions and subagents read most, how often, by whom, at what token cost.

Reads only: every *.jsonl transcript (main sessions and subagents/) under ~/.claude/projects/-diagram* whose records fall in the
window [SINCE, UNTIL) (UTC ISO; default the 7 days 2026-11-30T00:00Z to 2026-12-07T24:00Z), and the matching *.meta.json for a
subagent's agentType. A transcript whose first prompt holds a `BUILDER-BRIEF` line is a builder whatever its type.

A READ OF A .md FILE is one of:
- a Read tool call whose file_path ends .md;
- a Grep tool call whose path or glob names a .md file;
- a Bash call whose command names a .md path AND runs cat, head, tail, sed, awk, less, grep, rg or wc; the result's bytes are
  split equally among the .md paths it names (an upper bound for one file where the command also ran something else);
- a Bash `make plan-section` call (prints plan.md or plan-done.md text without naming it), counted to `<plan.md via plan-section>`;
- a nested_memory attachment (a folder CLAUDE.md attached when a file under it is read), its content's bytes.
Paths are made repo-relative by stripping /diagram/, /diagram/.worktrees/<tree>/ and /diagram/.clones/<clone>/.

COSTS (bytes are UTF-8 bytes of the tool result's text; tokens an ESTIMATE at 4 bytes a token):
- ENTRY tokens: the result's bytes / 4 - what the read adds to the context once (billed as a cache write or fresh input);
- CARRIED token-calls: the result's tokens times the transcript's later model calls (distinct assistant message ids after it),
  each re-reading it from the prompt cache at about a tenth of the input price; an upper bound, since a compaction drops it.

Usage: md_reads.py [SINCE] [UNTIL] [TREE]  (TREE: where current file sizes are read, default /diagram/.worktrees/b2)
"""
import collections, glob, json, os, re, sys

SINCE = sys.argv[1] if len(sys.argv) > 1 else '2026-11-30T00:00:00Z'
UNTIL = sys.argv[2] if len(sys.argv) > 2 else '2026-12-08T00:00:00Z'
TREE = sys.argv[3] if len(sys.argv) > 3 else '/diagram/.worktrees/b2'
HOME = os.path.expanduser('~/.claude/projects')

PREFIX = re.compile(r'^/diagram/(?:\.worktrees/[^/]+/|\.clones/[^/]+/)?')
MDPATH = re.compile(r'(?:(?<=\s)|(?<=^)|(?<=[\'"=<]))([\w./@+-]*[\w-]\.md)\b')
READERS = re.compile(r'\b(cat|head|tail|sed|awk|less|grep|egrep|rg|wc|nl)\b')
PLANSEC = re.compile(r'\bmake\s+plan-section\b')


def norm(p):
    p = PREFIX.sub('', p)
    return p


def result_text(content):
    if isinstance(content, str):
        return content
    return '\n'.join(b.get('text', '') for b in content or [] if isinstance(b, dict) and b.get('type') == 'text')


LINENO = re.compile(r'^(\s*\d+[\t\u2192]|[^\s:]*:?\d+[:-])')
_LINES = {}


def file_lines(fp):
    """The set of the file's lines (stripped) as it is now: the TREE's copy, else /diagram's, else an absolute path; None where none."""
    if fp not in _LINES:
        got = None
        for p in (os.path.join(TREE, fp), os.path.join('/diagram', fp), fp):
            if os.path.isfile(p):
                with open(p, errors='replace') as f:
                    got = set(l.strip() for l in f)
                break
        _LINES[fp] = got
    return _LINES[fp]


def matched(text, lines):
    """Bytes of the result's lines of 20 characters or more found in the file (a grep -n or cat -n prefix stripped): a LOWER bound."""
    n = 0
    for l in text.split('\n'):
        t = l.strip()
        if len(t) < 20:
            continue
        if t in lines or LINENO.sub('', l).strip() in lines:
            n += len(l.encode()) + 1
    return n


def kind_of(path, first_prompt):
    if '/subagents/' in path:
        try:
            with open(path[:-len('.jsonl')] + '.meta.json') as f:
                t = json.load(f).get('agentType', '?')
        except (OSError, ValueError):
            t = '?'
        if 'BUILDER-BRIEF' in first_prompt and t != 'builder':
            return 'builder(' + t + ')'
        return t
    if 'BUILDER-BRIEF' in first_prompt:
        return 'builder(headless)'
    return 'session'


def targets(tool, inp):
    """The .md files a call reads, with the share of its result each gets; empty when it reads none."""
    if tool == 'Read':
        p = inp.get('file_path', '')
        return [norm(p)] if p.endswith('.md') else []
    if tool == 'Grep':
        s = '%s %s' % (inp.get('path', ''), inp.get('glob', ''))
        ps = [norm(m) for m in MDPATH.findall(s)]
        return ps
    if tool == 'Bash':
        cmd = inp.get('command', '')
        if PLANSEC.search(cmd):
            return ['<plan.md via plan-section>']
        if not READERS.search(cmd):
            return []
        return sorted(set(norm(m) for m in MDPATH.findall(cmd)))
    return []


def scan(path, rows, mem):
    pending = {}  # tool_use_id -> (files, tool)
    events = []  # (files, tool, bytes, call index at result)
    calls = set()
    order = []
    first_prompt = None
    inwin = False
    with open(path, errors='replace') as f:
        for line in f:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            ts = r.get('timestamp', '')
            if ts and SINCE <= ts < UNTIL:
                inwin = True
            elif ts:
                continue
            t = r.get('type')
            msg = r.get('message') or {}
            if t == 'user' and first_prompt is None:
                c = msg.get('content')
                first_prompt = c if isinstance(c, str) else ' '.join(
                    b.get('text', '') for b in c or [] if isinstance(b, dict))
            if t == 'assistant':
                mid = msg.get('id')
                if mid and mid not in calls:
                    calls.add(mid)
                    order.append(mid)
                for b in msg.get('content') or []:
                    if isinstance(b, dict) and b.get('type') == 'tool_use':
                        fs = targets(b.get('name'), b.get('input') or {})
                        if fs:
                            pending[b.get('id')] = (fs, b.get('name'))
            elif t == 'user':
                c = msg.get('content')
                if isinstance(c, list):
                    for b in c:
                        if isinstance(b, dict) and b.get('type') == 'tool_result' and b.get('tool_use_id') in pending:
                            fs, tool = pending.pop(b['tool_use_id'])
                            events.append((fs, tool, result_text(b.get('content')), len(order), ts[:10]))
            elif t == 'attachment':
                a = r.get('attachment') or {}
                if a.get('type') == 'nested_memory':
                    c = a.get('content') or ''
                    if isinstance(c, dict):  # {path, type, content, contentDiffersFromDisk}
                        c = c.get('content') or ''
                    events.append(([norm(a.get('path', ''))], 'nested_memory', c, len(order), ts[:10]))
    if not inwin:
        return
    kind = kind_of(path, first_prompt or '')
    total = len(order)
    for fs, tool, text, at, day in events:
        whole = len(text.encode())
        later = total - at
        for fp in fs:
            n = whole / len(fs)
            if tool in ('Bash', 'Grep'):
                lines = file_lines(fp)
                if lines is not None:  # LINE-MATCHED: only the result's lines found in the file as it is now
                    n = matched(text, lines)
            rows.append((fp, kind, tool, n, later, path, whole / len(fs), day))


def main():
    rows = []
    files = [p for d in glob.glob(os.path.join(HOME, '-diagram*')) for p in glob.glob(d + '/**/*.jsonl', recursive=True)]
    since_epoch = __import__('datetime').datetime.fromisoformat(SINCE.replace('Z', '+00:00')).timestamp()
    files = [p for p in files if os.path.getmtime(p) >= since_epoch]
    for p in files:
        scan(p, rows, None)
    by = collections.defaultdict(lambda: {'reads': 0, 'bytes': 0.0, 'carried': 0.0, 'kinds': collections.Counter(),
                                         'kbytes': collections.Counter(), 'tools': collections.Counter(),
                                         'transcripts': set(), 'max': 0.0, 'whole': 0.0})
    for fp, kind, tool, n, later, path, whole, day in rows:
        e = by[fp]
        e['whole'] += whole
        e['reads'] += 1
        e['bytes'] += n
        e['carried'] += n / 4 * later
        e['kinds'][kind] += 1
        e['kbytes'][kind] += n
        e['tools'][tool] += 1
        e['transcripts'].add(path)
        e['max'] = max(e['max'], n)

    def size(fp):
        for p in (os.path.join(TREE, fp), os.path.join('/diagram', fp), fp):
            if os.path.isfile(p):
                return os.path.getsize(p)
        return None

    print('window %s .. %s; transcripts scanned %d; .md read events %d; distinct files %d' % (
        SINCE, UNTIL, len(files), len(rows), len(by)))
    alltok = sum(e['bytes'] for e in by.values()) / 4
    print('all .md reads: entry tokens %.0f; carried token-calls %.0f' % (alltok, sum(e['carried'] for e in by.values())))
    print()
    print('RANK by entry tokens, files now over 20 KB (20,480 bytes) or with one read over 20 KB:')
    print('rank | file | size now (bytes) | reads | transcripts | entry tokens | whole-output tokens | carried token-calls '
          '| max one read (bytes) | by agent type (reads/entry tokens) | by tool')
    ranked = sorted(by.items(), key=lambda kv: -kv[1]['bytes'])
    i = 0
    for fp, e in ranked:
        s = size(fp)
        if not ((s or 0) > 20480 or e['max'] > 20480 or fp.startswith('<')):
            continue
        i += 1
        kinds = ', '.join('%s %d/%.0fk' % (k, c, e['kbytes'][k] / 4000) for k, c in e['kinds'].most_common(6))
        tools = ', '.join('%s %d' % kv for kv in e['tools'].most_common())
        print('%d | %s | %s | %d | %d | %.0f | %.0f | %.0f | %.0f | %s | %s' % (
            i, fp, '-' if s is None else s, e['reads'], len(e['transcripts']), e['bytes'] / 4, e['whole'] / 4, e['carried'],
            e['max'], kinds, tools))
        if i >= 60:
            break
    print()
    print('TOP 25 of all .md files by entry tokens (any size):')
    for fp, e in ranked[:25]:
        s = size(fp)
        print('%s | size %s | reads %d | entry tokens %.0f | carried %.0f' % (
            fp, '-' if s is None else s, e['reads'], e['bytes'] / 4, e['carried']))
    print()
    print('CLASSES (generated bundles and per-feature files): class | files | reads | transcripts | entry tokens | carried')
    classes = [('lane tier-review bundles .git/l7r-lane/reviews/*.md', re.compile(r'^\.git/l7r-lane/reviews/')),
               ('check bundles /tmp/l7r-check/*/MANIFEST.md', re.compile(r'^/tmp/l7r-check/.*MANIFEST\.md$')),
               ('specs/*/tasks.md', re.compile(r'^specs/[^/]+/tasks\.md$')),
               ('specs/*/plan.md read directly', re.compile(r'^specs/[^/]+/plan\.md$')),
               ('specs/*/spec.md', re.compile(r'^specs/[^/]+/spec\.md$')),
               ('specs/*/request.md', re.compile(r'^specs/[^/]+/request\.md$')),
               ('folder CLAUDE.md files', re.compile(r'(^|/)CLAUDE\.md$')),
               ('scripts/container/**.md (builder rules)', re.compile(r'^scripts/container/'))]
    for name, rx in classes:
        fs = [(fp, e) for fp, e in by.items() if rx.search(fp)]
        print('%s | %d | %d | %d | %.0f | %.0f' % (
            name, len(fs), sum(e['reads'] for _, e in fs), len(set().union(*[e['transcripts'] for _, e in fs])) if fs else 0,
            sum(e['bytes'] for _, e in fs) / 4, sum(e['carried'] for _, e in fs)))
    print()
    print('BY DAY, the top 8 files: file | day: reads/entry tokens (k) ...')
    for fp, e in ranked[:8]:
        d = collections.defaultdict(lambda: [0, 0.0])
        for r in rows:
            if r[0] == fp:
                d[r[7]][0] += 1
                d[r[7]][1] += r[3] / 4
        print('%s | %s' % (fp, ', '.join('%s %d/%.0fk' % (k[5:], v[0], v[1] / 1000) for k, v in sorted(d.items()))))
    print()
    print('BY AGENT TYPE (all .md reads): type | reads | entry tokens')
    kt = collections.Counter()
    kc = collections.Counter()
    for fp, kind, tool, n, later, path, whole, day in rows:
        kt[kind] += n / 4
        kc[kind] += 1
    for k, v in kt.most_common():
        print('%s | %d | %.0f' % (k, kc[k], v))


main()
