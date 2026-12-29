// The script of a clone and what is carried between it and the repository it was made from: refs by name and by pattern, a tag of its own, a
// ref on a file, the stash, a git directory moved away and back, and the files of git's own that it cannot read. Asked of the real git and of
// the one in memory.

use std::path::Path;

use super::super::top;
use super::real_git;
use crate::given;

// A step a line: the directory it is asked in, then its words, `@` for the directory all of them stand in and `$` for the last answer. A
// step in `put` writes a file, a line a word, one in `mv` moves one, and `rm` and `rmdir` take a file and a directory away.
const SCRIPT: &str = "\
a init -q -b main
put @/a/f.md one
a add -A
a commit -qm one
a clone -q @/none @/d
a clone -q @/a @/a/in/c
a clone -q @/a @/a/in/c
a/in/c rev-parse HEAD
a/in/c rev-parse -q --verify refs/remotes/origin/main
a/in/c symbolic-ref HEAD
a/in/c status --porcelain
put @/a/in/c/w.md two
a/in/c add -A
a/in/c commit -qm two
a/in/c tag -a v1 -m t
a/in/c tag -a v1 -m t
a/in/c rev-parse v1
a/in/c rev-parse v1^{commit}
a/in/c log -1 --format=%s v1
a/in/c hash-object -w w.md
a/in/c update-ref refs/blobs/one $
a/in/c rev-parse refs/blobs/one
a/in/c update-ref refs/karo/done/T01 HEAD
a/in/c branch staging
a/in/c for-each-ref --format=%(objecttype)|%(objectname)|%(*objectname)|%(refname) refs/heads refs/karo refs/tags refs/blobs
a fetch -q --no-tags @/a/in/c HEAD refs/karo/done/T01:refs/karo/one refs/heads/staging:refs/heads/staging
a for-each-ref --format=%(objectname)|%(refname)
a fetch -q @/a/in/c refs/karo/*:refs/karo/* staging:staging
a for-each-ref --format=%(objecttype)|%(objectname)|%(*objectname)|%(refname)
a fetch -q @/a/in/c none:none
a update-ref refs/x/d HEAD
a fetch -q --no-tags @/a/in/c HEAD:refs/x/d/e
a commit -q --allow-empty -m three
a update-ref refs/heads/side HEAD
a fetch -q --no-tags @/a/in/c main:side
a log -1 --format=%s side
a rev-list --count HEAD --not --glob=refs/*
a rev-list --count --glob=refs/*
a for-each-ref --count=1 --contains HEAD refs/heads refs/karo
a for-each-ref --contains HEAD~1 --format=%(refname) refs/heads refs/karo
a for-each-ref --contains nowhere refs/heads
a branch --show-current
a checkout -q --detach
a branch --show-current
a branch -q quiet
a for-each-ref --count=1 --contains HEAD refs/karo
a commit -q --allow-empty -m four
a rev-list --count HEAD --not --glob=refs/*
a clone -q @/a @/e
e rev-parse HEAD
e symbolic-ref -q HEAD
e for-each-ref --format=%(objectname)|%(refname) refs/heads
a/in/c stash push -q -m none
a/in/c log -g --format=%H|%gd refs/stash --
put @/a/in/c/w.md aside
a/in/c stash push -q -m older
put @/a/in/c/w.md again
a/in/c stash push -q -m newer
a/in/c log -g --format=%H|%gd refs/stash --
a/in/c rev-parse stash@{1}
a/in/c log -1 --format=%s stash@{1}
a/in/c show stash@{1}:w.md
a/in/c status --porcelain
a/in/c push -q @/a refs/stash:refs/kept/top HEAD:refs/kept/head
a for-each-ref --format=%(objectname)|%(refname) refs/kept
a commit -q --allow-empty -m dated --date=@1600000000
a log -1 --format=%at
a/in/c push -q @/a HEAD:refs/heads/side HEAD:refs/kept/more
a for-each-ref --format=%(objectname)|%(refname) refs/kept refs/heads/side
a/in/c push -q @/a HEAD:short
a log -1 --format=%s short
a/in/c worktree add -q --detach @/a/in/w
mv @/a/in/c/.git @/a/parked.git
a --git-dir @/a/parked.git rev-parse HEAD
a --git-dir @/a/parked.git worktree list --porcelain
a --git-dir @/a/parked.git for-each-ref --format=%(objectname)|%(refname) refs/heads
mv @/a/parked.git @/a/in/c/.git
a/in/c reset -q --hard
a/in/c status --porcelain
a/in/w status --porcelain
a/in/w rev-parse HEAD
put @/a/in/w/.git gitdir:/nowhere
a/in/w status --porcelain
put @/a/in/c/.git/index garbled
a/in/c status --porcelain
a checkout -q main
a log -g --date=unix --format=%H HEAD
put @/a/.gitignore kept/one.md
put @/a/plain.txt plain
a add -A
a commit -q --allow-empty -m five
a log -g -1 --date=unix --format=%H HEAD
a clone -q --shared --no-checkout @/a @/n
n rev-parse HEAD
n log -g --date=unix --format=%H HEAD
n checkout -q --detach HEAD~1
n status --porcelain
n ls-files
a commit -q --allow-empty -m six
a rev-parse HEAD
n fetch -q @/a $
a rev-parse HEAD
n cat-file -e $";

// The answers of `git` to each step of `script` under a directory of its own, each id named by its place among those met.
fn asked(script: &str, git: &dyn Fn(&str, &[&str]) -> (i32, String)) -> Vec<String> {
    let at = top("clones");
    for dir in ["a", "e", "n"] {
        std::fs::create_dir(Path::new(at.as_str()).join(dir)).unwrap();
    }
    let (mut said, mut met, mut last) = (Vec::new(), Vec::new(), String::new());
    for line in script.lines() {
        let step = line.replace("@/", &format!("{}/", *at)).replace('$', &last);
        let words: Vec<&str> = step.split(' ').collect();
        match words[..] {
            ["put", path, ref lines @ ..] => {
                std::fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
                let lines = lines.iter().map(|l| format!("{l}\n"));
                std::fs::write(path, lines.collect::<String>()).unwrap();
            }
            ["rm", path] => std::fs::remove_file(path).unwrap(),
            ["rmdir", path] => std::fs::remove_dir_all(path).unwrap(),
            ["mv", from, to] => std::fs::rename(from, to).unwrap(),
            _ => {
                let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
                let (code, out) = git(
                    &format!("{}/{}", *at, words[0]),
                    &[&who[..], &words[1..]].concat(),
                );
                out.trim_end().clone_into(&mut last);
                let mut shown = last.replace(at.as_str(), "@");
                for word in last.split(|c: char| !c.is_ascii_hexdigit()) {
                    if word.len() == 40 && !met.contains(&word.to_owned()) {
                        met.push(word.to_owned());
                    }
                }
                // a patch's row of its files' own ids, which no reader asks
                let rows = shown.lines().filter(|l| !l.starts_with("index "));
                shown = rows.collect::<Vec<_>>().join("\n");
                for (n, id) in met.iter().enumerate() {
                    shown = shown.replace(id, &format!("<{n}>"));
                }
                // where a join stopped is told in prose no reader asks
                let told = ["merge", "checkout", "cherry-pick"];
                if words.iter().any(|w| told.contains(w)) {
                    shown.clear();
                }
                said.push(format!("{line}: {code} {shown}"));
            }
        }
    }
    said
}

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_clones_and_carries_as_the_real_git_does() {
    compared(SCRIPT);
}

// Each answer to `script` of the git in memory held to the real git's.
pub(super) fn compared(script: &str) {
    let real = asked(script, &|at, words| {
        let said = real_git(at, words);
        (said.code, said.out)
    });
    // a thread that holds one repository makes each other one in memory
    let first = top("clones-first");
    crate::run(&first, &["init", "-q"]);
    let held = asked(script, &|at, words| {
        let said = given(Path::new(at), words, "").unwrap();
        let out = String::from_utf8(said.stdout).unwrap();
        (said.status.code().unwrap(), out)
    });
    let wrong = held.iter().zip(&real).filter(|(h, r)| h != r);
    let wrong: Vec<String> = wrong.map(|(h, r)| format!("held {h}\nreal {r}")).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
