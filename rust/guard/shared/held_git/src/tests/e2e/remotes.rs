// The fourth script: a repository, a bare one beside it and a second clone's stand-in, each pushing to the bare one and fetching from it,
// asked of the real git and of the one in memory; and what is asked by a commit's own date.

use std::path::Path;

use super::super::top;
use super::real_git;
use crate::given;

// A step a line: the directory it is asked in, then its words, `@` for the directory all of them stand in.
const SCRIPT: &str = "\
a init -q -b main @/a
b init -q -b main @/b
a init -q --bare -b main @/far.git
a commit -q --allow-empty -m one --date 2024-02-29T23:59:07Z
a log -1 --format=%at
a commit -q --allow-empty -m two --date 1970-01-01T00:00:09Z
a log -1 --format=%at
a init -q -b main @/a
a log --format=%s
a push -q far HEAD:refs/heads/main
a fetch -q far
a remote add far @/far.git
a remote set-url far @/none.git
a fetch -q far
a remote set-url other @/far.git
a remote set-url far @/far.git
a fetch -q far main
a push -q far nowhere:refs/heads/main
a push -q far HEAD:refs/heads/main
a push -q far HEAD~1:refs/heads/side
a push -q far HEAD~1:main
a push -q far HEAD:main
a push -q far HEAD~1:fresh
a push -q far HEAD:fresh
a push -q far refs/heads/main:whole
a update-ref refs/tags/first HEAD~1
a push -q far first:marked
a push -q far HEAD~1:refs/heads/main
a for-each-ref --format=%(refname)%09%(subject)
far.git for-each-ref --format=%(refname)%09%(subject)
far.git log --format=%s main
b commit -q --allow-empty -m other
b push -q @/far.git HEAD:refs/heads/main
b log --format=%s refs/heads/none
b remote add origin @/far.git
b fetch -q origin none
b fetch -q origin main
b log --format=%s refs/remotes/origin/main
b rev-parse -q --verify refs/remotes/origin/none
b fetch -q origin
b log --format=%s refs/remotes/origin/side
b for-each-ref --format=%(refname)%09%(subject) refs/heads refs/remotes/origin/main refs/remotes/origin/side
b fetch -q @/a main
. remote add far @/far.git
b remote get-url --push origin
b remote get-url --push none
a push -q far main
a commit -q --allow-empty -m three
a push -q far HEAD:main
a push -q far HEAD:kept
far.git for-each-ref --format=%(refname)%09%(subject)
a remote remove none
a remote remove far
a for-each-ref --format=%(refname)%09%(subject)
a fetch -q far";

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_pushes_and_fetches_as_the_real_git_does() {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let asked = |git: &dyn Fn(&str, &[&str]) -> (i32, String)| {
        let at = top("remotes");
        for dir in ["a", "b"] {
            std::fs::create_dir(Path::new(at.as_str()).join(dir)).unwrap();
        }
        let mut said = Vec::new();
        for step in SCRIPT.lines() {
            let step = step.replace('@', &at);
            let words: Vec<&str> = step.split(' ').collect();
            let words = [&who[..], &words[1..]].concat();
            let dir = step.split(' ').next().unwrap();
            let (code, out) = git(&format!("{}/{dir}", *at), &words);
            said.push(format!("{step}: {code} {}", out.trim_end()).replace(at.as_str(), "@"));
        }
        said
    };
    let real = asked(&|at, words| {
        let said = real_git(at, words);
        (said.code, said.out)
    });
    // a thread that holds one repository makes each other one in memory
    let first = top("remotes-first");
    crate::run(&first, &["init", "-q"]);
    let held = asked(&|at, words| {
        let said = given(Path::new(at), words, "").unwrap();
        (
            said.status.code().unwrap(),
            String::from_utf8(said.stdout).unwrap(),
        )
    });
    assert_eq!(held, real);
}
