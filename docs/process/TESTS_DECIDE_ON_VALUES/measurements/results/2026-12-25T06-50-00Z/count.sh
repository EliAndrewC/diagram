# the tests in each e2e test module of the Rust tooling: a file of its own (e2e.rs, or a file under an e2e/), or an inline `mod e2e {`
for f in $(git ls-files 'rust/*.rs' | grep -E '(^|/)e2e(\.rs$|/)'); do echo "$(grep -c '^ *#\[test\]' "$f") $f"; done
for f in $(git grep -l 'mod e2e {' -- 'rust/*.rs'); do echo "$(awk '/mod e2e \{/{on=1; match($0,/^ */); end=sprintf("%*s}",RLENGTH,"")} on&&$0==end{on=0} on&&/^ *#\[test\]/{n++} END{print n+0}' "$f") $f:inline"; done
