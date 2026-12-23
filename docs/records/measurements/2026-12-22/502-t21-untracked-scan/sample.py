import os,sys,time
end=time.time()+float(sys.argv[1]); out=open(sys.argv[2],'w'); live={}
def cl(p):
    try: return open(f'/proc/{p}/cmdline','rb').read().decode('utf8','replace').replace('\0',' ').replace('\n','; ').replace('\t',' ')
    except OSError: return ''
def pp(p):
    try: return int(open(f'/proc/{p}/stat').read().rsplit(')',1)[1].split()[1])
    except OSError: return 0
known=set()
while time.time()<end:
    now=time.time(); pids={int(d) for d in os.listdir('/proc') if d.isdigit()}
    for p in list(live):
        if p not in pids:
            s,c,cwd,ch=live.pop(p); out.write(f'{s:.2f}\t{now-s:.2f}\t{cwd}\t{c}\t{ch}\n'); out.flush()
    for p in pids-known:
        c=cl(p)
        if not c: continue
        if c.split(' ')[0].rsplit('/',1)[-1]!='git' or not ('--others' in c or ' status ' in c): continue
        try: cwd=os.readlink(f'/proc/{p}/cwd')
        except OSError: cwd='?'
        ch=[];q=p
        for _ in range(8):
            q=pp(q)
            if q<=1: break
            ch.append(cl(q)[:240])
        live[p]=(now,c,cwd,' <- '.join(ch))
    known=pids
    time.sleep(0.03)
