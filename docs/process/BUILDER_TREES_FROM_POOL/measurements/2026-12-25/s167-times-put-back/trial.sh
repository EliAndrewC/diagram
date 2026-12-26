# three crates in a chain; the lowest crate's file is written over and back by git, its time left new or given back
set -e
cd "$(dirname "$0")"; rm -rf p tgt; mkdir -p p/{a,b,c}/src; cd p
printf '[workspace]\nmembers=["a","b","c"]\nresolver="2"\n' > Cargo.toml
for x in a b c; do printf '[package]\nname="%s"\nversion="0.1.0"\nedition="2021"\n[dependencies]\n' $x > $x/Cargo.toml; done
echo 'a={path="../a"}' >> b/Cargo.toml; echo 'b={path="../b"}' >> c/Cargo.toml
echo 'pub fn a(){}' > a/src/lib.rs; echo 'pub fn b(){a::a()}' > b/src/lib.rs; echo 'pub fn c(){b::b()}' > c/src/lib.rs
export CARGO_TARGET_DIR=$PWD/../tgt
git init -q; git add -A; git -c user.name=t -c user.email=t@t commit -qm one
echo 'pub fn a(){} pub fn z(){}' > a/src/lib.rs; git -c user.name=t -c user.email=t@t commit -qam two; git checkout -q --detach HEAD~
n() { ~/.cargo/bin/cargo build --offline 2>&1 | grep -c Compiling || true; }
echo "first build: $(n)"; echo "again: $(n)"
cp -p a/src/lib.rs ../kept; sleep 1; git checkout -q master 2>/dev/null || git checkout -q main; git checkout -q --detach HEAD~
echo "after the round trip, time new: $(n)"
cp -p a/src/lib.rs ../kept; sleep 1; git checkout -q master 2>/dev/null || git checkout -q main; git checkout -q --detach HEAD~; touch -r ../kept a/src/lib.rs
echo "after the round trip, time put back: $(n)"
cp -p a/src/lib.rs ../kept; sleep 1; git checkout -q master 2>/dev/null || git checkout -q main; echo "built at the other content: $(n)"
find ../tgt -name invoked.timestamp -newer ../kept | wc -l | sed 's/^/units marked since: /'
