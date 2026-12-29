# lays out each case as its builder met it: the tree before the repair, the ejected change in it, and promotion's output
import subprocess,os,re,sys
src=open(__file__.rsplit('/',1)[0]+'/repairs.py').read().split('runs=C.default')[0];exec(src)
D='/ext/builds/scratch/standalone-s2860-trial/';W='/diagram/.worktrees/coordinator'
for r in 'r725 r726 r739 r744 r750 r755 r764 r763 r766 r768'.split():
    x=reps[r];c=done[r]['commit'];t=D+r
    os.makedirs(t,exist_ok=True)
    subprocess.run(f'git archive {c}^ -- rust scripts tests Makefile .settings docs/instructions .claude/agents | tar -x --no-same-permissions -C {t} 2>/dev/null',shell=True,cwd=W)
    if x['why']=='red':
        for e in x['ejected']:
            p=subprocess.run(['git','show','--format=','--binary',e],cwd=W,capture_output=True).stdout
            q=subprocess.run(['git','apply','--reject','--exclude=specs/*','--exclude=research/*','--exclude=docs/*','--exclude=.tooling/*','-'],cwd=t,input=p,capture_output=True)
            print(r,'apply',q.returncode,[l for l in q.stderr.decode().split('\n') if 'Rejected' in l or 'does not' in l][:6])
    log=open(str(x['attempt']).split(' ')[0],errors='replace').read()
    keep=[];on=0
    for l in log.split('\n'):
        if re.search(r'panicked at|AGAIN|^failures:|FAILED|^error',l):on=14
        if on>0:keep.append(l[:1200]);on-=1
    open(t+'/RED.txt','w').write('\n'.join(keep)[:30000])
    print(r,len(keep),c[:10])
