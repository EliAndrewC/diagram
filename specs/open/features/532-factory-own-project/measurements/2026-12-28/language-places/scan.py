# Where the factory's Rust code, tests and comments aside, holds a word of Rust, cargo or make in a text of its own (F532.T13).
# At the tree's top: make split-count LIST=factory > <list>; python3 -I scan.py <list> [<places.tsv to write>]
# One line of a string literal is one place. Not seen: names of functions, comments, and what a text says in other words, "/src/" say.
import collections, json, re, subprocess, sys
WORDS=[('cargo',r'\bcargo\b|\bcargo-|CARGO_|Cargo\.(?:toml|lock)|nextest|\btarget/'),('rust tools',r'\brustc\b|\brustfmt\b|\bclippy\b|llvm|\bRUST[A-Z_]*\b|\brust-|toolchain|rlib|rmeta'),('crate',r'\bcrates?\b|CRATE\b'),('rs file',r'\.rs\b|^rs$|mod\.rs|\bfn |#\[|::tests|\brust/|\bRust\b'),('make',r'\bmake\b|Makefile|\.mk\b|MAKE')]
WR=[(n,re.compile(p)) for n,p in WORDS]
def lex(s):
    """yield (kind,line,text): str, comment, code"""
    i=0;n=len(s);line=1;code=[];cl=1
    while i<n:
        c=s[i]
        if s.startswith('//',i):
            j=s.find('\n',i); j=n if j<0 else j
            yield 'com',line,s[i:j]; i=j; continue
        if s.startswith('/*',i):
            j=s.find('*/',i); j=n if j<0 else j+2
            yield 'com',line,s[i:j]; line+=s.count('\n',i,j); i=j; continue
        m=re.compile(r'b?r(#*)"').match(s,i) if c in 'rb' and (i==0 or not(s[i-1].isalnum() or s[i-1]=='_')) else None
        if m:
            e='"'+m.group(1); j=s.find(e,m.end()); j=n if j<0 else j
            yield 'str',line,s[m.end():j]; line+=s.count('\n',i,j); i=j+len(e); continue
        if c=='"':
            j=i+1
            while j<n and s[j]!='"': j+=2 if s[j]=='\\' else 1
            yield 'str',line,s[i+1:j]; line+=s.count('\n',i,j+1); i=j+1; continue
        if c=="'":
            m=re.compile(r"'(\\u\{[^}]*\}|\\x..|\\.|[^\\'])'").match(s,i)
            if m: i=m.end(); continue
        if c=='{' or c=='}' or c==';' : yield 'p',line,c
        elif c=='#' and s.startswith('#[cfg(test)]',i): yield 'p',line,'T'
        if c=='\n': line+=1
        i+=1
def istest(p):
    return bool(re.search(r'(^|/)(tests?|testkit|fixtures?)(/|\.rs$)|_tests?\.rs$|/tests_[^/]*$|test_[^/]*\.rs$|testkit',p))
out=[]
for p in [l.strip() for l in open(sys.argv[1])]:
    if not p.endswith('.rs'): continue
    s=open(p,errors='replace').read()
    d=0;pend=False;tdepth=None
    for k,l,t in lex(s):
        if k=='p':
            if t=='T': pend=True
            elif t=='{':
                if pend and tdepth is None: tdepth=d
                pend=False; d+=1
            elif t=='}':
                d-=1
                if tdepth is not None and d==tdepth: tdepth=None
            elif t==';': pend=False
            continue
        if k!='str': continue
        test=istest(p) or tdepth is not None
        for ln,tx in enumerate(t.split('\n')):
            w=[n for n,r in WR if r.search(tx)]
            if w: out.append((p,l+ln,'test' if test else 'work',w,tx.strip()))
T=set(re.findall(r'^([a-z_][a-z0-9_-]*)(?: [a-z][a-z0-9_ -]*)?:(?!=)',subprocess.run('cat Makefile scripts/make/*.mk',shell=True,capture_output=True,text=True).stdout,re.M))
OWN=re.compile(r'(?:\.\./)*(?:rust/)?(?:gate|guard|browser|embed)/[\w./*{}<>-]*|rust/(?:gate|guard|browser|embed)\b')
LANG=re.compile(r'\bcargo\b|\bcargo-|CARGO_|Cargo\.(?:toml|lock)|nextest|\brustc\b|rustfmt|clippy|llvm|RUST[A-Z_]*\b|\brust-|toolchain|rlib|rmeta|\bcrates?\b|CRATE\b|\.rs\b|^rs$|\bfn |#\[|::tests|\brust/|\bRust\b')
def kind(p,t):
    if re.search('crates/rustc(_base)?/',p): return 'rustc'
    mk=[w for w in re.findall(r'\bmake (?:-\S+ )*([a-z][a-z0-9-]+)',t) if w in T]
    starts=t in('make','MAKE') or bool(re.search(r'MAKEFLAGS|MAKELEVEL|MAKEOVER|MAKEFILES|MAKE_GOAL',t))
    rest=OWN.sub('',t)
    rest2=re.sub(r'CRATE=\S*','',rest) if mk else rest
    if LANG.search(rest2): 
        return 'lang'
    if mk: return 'names a command'
    if starts: return 'make itself'
    if re.search(r'Makefile|\.mk\b|scripts/make|\$\(MAKE\)',t): return 'reads make files'
    if OWN.search(t): return 'own path'
    return 'word alone'
short=lambda p:p.replace('rust/gate/crates/','G/').replace('rust/guard/shared/','S/').replace('rust/guard/','U/').replace('/src/','/')
RULES=[
('kit',r'^G/(rustc|rustc_base|comments)/'),
('kit',r'^G/checks/checks/(comment_form|coverage_marks|guard_deps|tree_scans|rust_tooling|main_refs|documents/(constant_tiers|regex_scans|escape_records|typed_costs|claude_md_quotes|task_readers)|ledger_readers|tool_signals|spec_paths)|^U/guards/case_tables|^U/suite_tools|^S/(git_seam|held_git)/|^G/core/build.rs|^G/lane_batch/run/fixup/head/step|^S/os/html_text|^G/plan/plan/sections/digests|^G/land_run/take_tip'),
('report',r'^G/(measure|measure_[a-z]+|pace|trials)/|^G/lane_watch/watchdog/(flag|progress|twice)|^S/event_log/|^G/core/measure/'),
('build',r'^U/upkeep/guards/scratch_sweep|^G/task_tree/builder_tree/(env|shed|built_times|layout)|^S/os/tool|^S/lane_facts/builder_brief/scratch|^U/run_state/guards/builder_pool_hooks|^G/lane_runner/runner/check|^G/land_hand_in/hand_in.rs|^G/lane_watch/watchdog/hooks/stall|^U/command_rules/guards/shell_check_hooks/disk_walk|^G/lane_base/ask'),
('check',r'^G/land_hand_in/hand_in/confirmed|^G/lane_tier/|^G/lane_base/attribute|^G/lane_batch/(fixup_carry/scratch|run/(bare|fixup|snapshot_base))|^G/lane_snapshot/|^G/lane/lane/develop_fix|^G/lane_dispatch/|^S/(base/light_builds|lane_facts/knobs|lane/repair_type|queue/builder_queue/repairs)|^G/tree/state|^G/land_run/(lib|long_runs|cheap)|^G/checks/checks/builder_steps'),
('words',r'^G/task_brief/builder_brief|^U/(builders|command_rules|session|run_state|upkeep)/|^G/task_tree/builder_tree/(back|base)|^S/base/make|^G/task_add/|^G/reviews/|^G/arbiter/arbiter/(bundle|home)|^G/land_hand_in/hand_in/plan|^G/land_filing/|^S/text/builder_pool'),
('kinds',r'^G/land_hand_in/|^G/lane_base/place|^G/lane_batch/(run/stream|fixup_carry/stands)|^G/land_carry/|^S/queue/|^G/plan/|^G/plan_procedure/|^G/task_brief/builder_done|^S/records/features/(numbered|work_type)|^G/tree/(delta|stamp)|^G/core/(change_kind|codeid)|^G/task_tick|^G/arbiter/arbiter/fixes|^G/process_checks|^S/paths|^G/split|^S/hooks|^S/tree_walk|^G/checks/checks/(file_scale|gm_attributions|audit_register|measurement_doc|house_style)|^G/land_run/named|^S/base/settings|^S/text'),
]
def group(p,k):
    s=short(p)
    if k in('names a command','make itself','reads make files','own path','word alone'): return k
    if k=='rustc': return 'kit'
    for g,r in RULES:
        if re.search(r,s): return g
    return 'own'
N = collections.Counter(); F = collections.defaultdict(set); rows = collections.defaultdict(list); tests = collections.Counter()
for p, l, k, w, t in out:
    if k != 'work':
        tests[p] += 1
        continue
    g = group(p, kind(p, t)); N[g] += 1; F[g].add(p); rows[p, g].append(l)
for g in sorted(N): print(g, N[g], 'places', len(F[g]), 'files')
print('all', sum(N.values()), 'places', len(set().union(*F.values())), 'files; in tests', sum(tests.values()), 'places', len(tests), 'files')
if len(sys.argv) > 2:
    with open(sys.argv[2], 'w') as f:
        f.write('file\tgroup\tlines\n')
        for (p, g), ls in sorted(rows.items()): f.write(p + '\t' + g + '\t' + ' '.join(map(str, ls)) + '\n')
if len(sys.argv) > 3:
    import random
    random.seed(13)
    for p, l, k, w, t in random.sample([x for x in out if x[2] == 'work'], 40): print(group(p, kind(p, t)), short(p), l, t[:110])
