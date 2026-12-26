# Builds the replay's harness: the engine's own selector (rust/gate/crates/rustc/src/rustc/kept/{readers,reach,reach/scope}.rs) copied to
# a scratch directory and changed in five places, so a NAMED crate's own tests are closed over too. Run from the tree's root:
#   python3 -I harness.py <scratch dir>     then rustc over <scratch>/src/main.rs, as results.md gives it
import re,sys,pathlib
S=pathlib.Path(sys.argv[1]); K=pathlib.Path("rust/gate/crates/rustc/src/rustc/kept"); kept=pathlib.Path("rust/gate/crates/rustc/src/rustc/kept.rs").read_text()
def fn(name):
    i=kept.index(f"fn {name}"); i=kept.rindex("\n",0,i)+1; return kept[i:kept.index("\n}\n",i)+3]
def sub(t,a,b,n=1):
    assert t.count(a)>=1,a; return t.replace(a,b) if n==0 else t.replace(a,b,n)
r=(K/"readers.rs").read_text(); r=r[:r.index("// The refusal where a crate names its readers")]
r=sub(sub(r,"use super::{metadata_list, re, World, TREE_READER};","use super::{metadata_list, re, TREE_READER};"),"use crate::Reply;\n","")
x=(K/"reach.rs").read_text()
# 1: a changed test starts the closure itself; 2: a changed helper or item of a test module is kept, and said (the task's whole-crate rule)
x=sub(x,"return Ok((!test).then(|| (func.name.clone(), kind, func.module.clone())));",
 "if test && !source.is_test(func.start) { crate::helper(&source.module); }\n        return Ok(Some((func.name.clone(), kind, func.module.clone())));")
x=sub(x,"""    if in_tests(&source.modules[i]) {
        return Ok(None);
    }
    let attribute = code.trim_start().starts_with("#[");
    if INERT.is_match(code).unwrap_or(false) && !attribute {
        return Ok(None);
    }""","""    let attribute = code.trim_start().starts_with("#[");
    if INERT.is_match(code).unwrap_or(false) && !attribute {
        return Ok(None);
    }
    if in_tests(&source.modules[i]) && !attribute { crate::helper(&source.module); }""")
# 3: a named crate's test functions are read; 4: every crate's reached tests and its count are given, the named ones' too
x=sub(x,"Unit::of(m, k < named.len(), ups","Unit::of(m, false, ups")
x=sub(x,"let each = dependents\n        .iter()","for (k, m) in named.iter().enumerate() { crate::own(m, units[k].tests.iter().map(|(id, p)| (p.clone(), reach[k].contains(id))).collect()); }\n    let each = dependents\n        .iter()")
# 5, the NAMED variant (env NAMED=1): a line inside a `use` declaration of several lines changes nothing, as its first line does; an
# attribute above a `use` likewise, and one above a field, a variant or a block is the item's it lies in
x=sub(x,'    let attribute = code.trim_start().starts_with("#[");',"""    let naming = std::env::var_os("NAMED").is_some();
    if naming && (0..=i).rev().take_while(|j| *j == i || !source.code[*j].contains(';')).any(|j| USE.is_match(&source.code[j]).unwrap_or(false)) {
        return Ok(None);
    }
    let attribute = code.trim_start().starts_with("#[");""")
x=sub(x,"        return below.and_then(name_at).map(Some).ok_or(());","""        if naming && below.is_some_and(|j| INERT.is_match(&source.code[j]).unwrap_or(false)) { return Ok(None); }
        if let Some(n) = below.and_then(name_at) { return Ok(Some(n)); }
        if !naming { return Err(()); }""")
r,x=(re.sub(r"pub\(in super::super\)","pub",t) for t in (r,x))
(S/"src/rustc/kept/readers.rs").write_text(r); (S/"src/rustc/kept/reach.rs").write_text(x)
(S/"src/rustc/kept/reach/scope.rs").write_text((K/"reach/scope.rs").read_text())
tr=kept[kept.index("static TREE_READER"):]; tr=tr[:tr.index(";\n")+2]
(S/"src/rustc/kept.rs").write_text("use std::collections::*;use std::path::{Path,PathBuf};use std::sync::LazyLock;use fancy_regex::Regex;\npub mod readers;pub mod reach;\npub use super::re;pub fn git_z(_:&Path,_:&[&str])->Vec<String>{Vec::new()}\n"+tr+"".join(map(fn,["metadata_list","relative","depended","rel_dir"])))
(S/"src/rustc.rs").write_text("""use std::path::{Path,PathBuf};
pub fn re(p:&str)->fancy_regex::Regex{let mut b=fancy_regex::RegexBuilder::new(p);b.backtrack_limit(usize::MAX);b.build().unwrap()}
pub fn rust_sources(d:&Path,o:&mut Vec<PathBuf>){for e in std::fs::read_dir(d).into_iter().flatten().flatten(){let p=e.path();if p.is_dir(){rust_sources(&p,o)}else if p.extension().is_some_and(|x|x=="rs"){o.push(p)}}}
pub mod kept;
""")
(S/"src/main.rs").write_text(r'''#![allow(warnings)]
// <root> <diff file> <crate dir>...: one line a crate - dir, tests, reached, helpers changed, readers - then each test: T reached, R a declared reader alone, U neither
use std::path::{Path,PathBuf};use std::sync::Mutex;use std::collections::BTreeSet;
mod rustc;
pub mod plan{pub fn git_line(_:&std::path::Path,_:&[&str])->String{std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap()}}
static HELP:Mutex<BTreeSet<String>>=Mutex::new(BTreeSet::new());
static OWN:Mutex<Vec<(PathBuf,Vec<(String,bool)>)>>=Mutex::new(Vec::new());
pub fn helper(m:&str){HELP.lock().unwrap().insert(m.to_owned());}
pub fn own(m:&Path,t:Vec<(String,bool)>){OWN.lock().unwrap().push((m.to_owned(),t));}
fn main(){
 let a:Vec<String>=std::env::args().collect();let root=Path::new(&a[1]);
 let m:Vec<PathBuf>=a[3..].iter().map(|c|root.join(c).join("Cargo.toml")).collect();
 match rustc::kept::reach::reached(root,&m,&[],"x"){Err(at)=>println!("ERR {at}"),Ok(r)=>{
  println!("C {}",r.changed.len());
  for h in HELP.lock().unwrap().iter(){println!("H {h}")}
  for (p,t) in OWN.lock().unwrap().iter(){
   let d=p.parent().unwrap().strip_prefix(root).unwrap().display().to_string();
   let rd=rustc::kept::readers::declared_readers(p);
   println!("N {d} {} {} {}",t.len(),t.iter().filter(|x|x.1).count(),t.iter().filter(|x|rd.iter().any(|r|x.0.starts_with(r.as_str()))).count());
   for x in t{let rr=rd.iter().any(|r|x.0.starts_with(r.as_str()));println!("{} {d} {}",if x.1{"T"}else if rr{"R"}else{"U"},x.0)}
  }}}
}
''')
