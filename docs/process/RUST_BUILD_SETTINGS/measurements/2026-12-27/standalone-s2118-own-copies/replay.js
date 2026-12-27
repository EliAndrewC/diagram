// Of the library seconds builders' trees compiled at a text built before (S2118), how much stood on a library of an EARLIER task's own compile
// whose text promotion had noted by then? node replay.js <repo root> <from> <to> <events dir>
const fs=require('fs'),path=require('path');const [,,root,from,to,dir]=process.argv;
const mans=[];(function w(d){for(const e of fs.readdirSync(d,{withFileTypes:true})){if(e.isDirectory()&&!['target','tests','src'].includes(e.name))w(path.join(d,e.name));else if(e.name=='Cargo.toml'&&fs.readFileSync(path.join(d,e.name),'utf8').includes('[package]'))mans.push(path.join(d,e.name))}})(path.join(root,'rust'));
const nameOf=m=>/^name = "([^"]+)"/m.exec(fs.readFileSync(m,'utf8'))[1];const names=Object.fromEntries(mans.map(m=>[m,nameOf(m)]));const below={};
for(const m of mans){let on=true;const ds=[];for(const l of fs.readFileSync(m,'utf8').split('\n')){if(l[0]=='[')on=!l.includes('dev-dep');const p=on&&/path = "([^"]+)"/.exec(l);if(p){const q=path.join(path.dirname(m),p[1],'Cargo.toml');if(names[q])ds.push(names[q])}}below[names[m]]=ds}
const clo=n=>{const s=new Set(),t=[n];while(t.length)for(const b of below[t.pop()]||[])if(!s.has(b)){s.add(b);t.push(b)}return s};
const L=[];for(const f of fs.readdirSync(dir).filter(f=>f.endsWith('.jsonl')))for(const l of fs.readFileSync(path.join(dir,f),'utf8').split('\n')){if(!l.includes('"units"')&&!l.includes('"shared-fill"'))continue;let e;try{e=JSON.parse(l)}catch{continue}if(e.src!='rust')continue;L.push(e)}
L.sort((a,b)=>a.t<b.t?-1:1);
// a library is known by its content and that of all it is built on, as its tree then stood
const lib=u=>/^lib/.test(u.kind)&&u.profile=='opt 0'&&u.content;
const sig=(k,st)=>[k,...clo(k)].sort().map(b=>b+(st[b]?.c||'?')).join();
const built=new Set(),noted=new Set(),state={};let n=0,tot=0,cn=0,cov=0;const by={},rest={};
for(const e of L){const tree=(e.clone||'').split('/').pop();const st=state[tree]??={};
 if(e.step=='shared-fill'){if(tree=='check')for(const k in st)noted.add(sig(k,st));continue}
 const us=(e.units||[]).filter(lib);
 // before the run: the copies an earlier task left; after it: what stands
 const old=Object.keys(st).filter(k=>!st[k].served&&st[k].task!=e.task).map(k=>[k,st[k]]);
 for(const u of us)st[u.crate]={c:u.content,served:u.served,task:e.task};
 if(tree!='check'&&/^b\d+$/.test(tree)&&e.t0>=from&&e.t0<=to){
  const own=new Set(old.filter(([k,v])=>st[k]===v&&noted.has(sig(k,st))).map(([k])=>k));
  for(const u of us)if(!u.served&&built.has(sig(u.crate,st))){n++;tot+=u.secs||0;const on=[...clo(u.crate)].some(b=>own.has(b));
   if(on){cn++;cov+=u.secs||0}const t=on?by:rest;t[e.task]=(t[e.task]||0)+(u.secs||0)}}
 if(tree=='check')for(const k in st)built.add(sig(k,st));}
const top=t=>Object.entries(t).sort((a,b)=>b[1]-a[1]).slice(0,10).map(([k,v])=>k+' '+v.toFixed(0)).join(', ');
console.log(`compiled though promotion had built this text and all below it: ${n} libraries, ${tot.toFixed(0)} s`);
console.log(`  on a noted copy an earlier task left: ${cn}, ${cov.toFixed(0)} s: ${top(by)}`);console.log(`  the rest: ${n-cn}, ${(tot-cov).toFixed(0)} s: ${top(rest)}`);
