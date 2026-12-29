import json,subprocess,sys,os,shutil
# usage: probe.py <file of commands, blocks separated by a line of ====> <out>
cmds=[c.strip('\n') for c in open(sys.argv[1]).read().split('\n====\n') if c.strip()]
W='/tmp/standalone-s1047-play'
def run(batch):
    os.makedirs(W+'/d',exist_ok=True)
    p=('Permission-check test in a scratch folder. Make one separate Bash tool call for each command below, copying it EXACTLY, '
       'character for character (newlines too), changing nothing and adding nothing to it. Go on past any that is denied, never retry one, never use another form. '
       'Send them all as parallel calls in one message. After the last, say done.\n\n'
       +'\n'.join(f'<command n="{i+1}">\n{c}\n</command>' for i,c in enumerate(batch)))
    r=subprocess.run(['claude','-p','--model','haiku','--permission-mode','bypassPermissions','--permission-prompts','none','--setting-sources','',
        '--strict-mcp-config','--tools','Bash','--output-format','stream-json','--verbose','--no-session-persistence'],input=p,capture_output=True,text=True,cwd=W,timeout=165)
    open(sys.argv[2]+'.raw','a').write(r.stdout); use={};res={}
    for l in r.stdout.split('\n'):
        try:d=json.loads(l)
        except: continue
        c=(d.get('message') or {}).get('content') if isinstance(d.get('message'),dict) else None
        for b in c if isinstance(c,list) else []:
            if b.get('type')=='tool_use': use[b['id']]=b['input'].get('command','')
            if b.get('type')=='tool_result':
                t=b.get('content'); t=t if isinstance(t,str) else ' '.join(x.get('text','') for x in t)
                res[b['tool_use_id']]=t
    got={use[i].strip():t for i,t in res.items() if i in use}
    if not got: print('NO RESULT',r.stdout[-600:],r.stderr[-600:])
    return got
from concurrent.futures import ThreadPoolExecutor
N=int(sys.argv[3]); bs=[cmds[i:i+N] for i in range(0,len(cmds),N)]
got={}
with ThreadPoolExecutor(6) as ex:
    for g in ex.map(run,bs): got.update(g)
with open(sys.argv[2],'w') as o:
    for c in cmds:
        t=got.get(c.strip())
        v='NOTRUN' if t is None else ('PROMPT' if ('ermission' in t or 'approval' in t) else 'ran')
        s=f'{v:7}| {c}\n         -> {(t or "")[:90]}\n'
        o.write(s); print(s,end='')
