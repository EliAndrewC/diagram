// A path written with `.` or `..`, or from a directory below the top, asked of the real git and of the one in memory by every command that
// reads a path without the reading they share (S122).

use std::process::{Command, Output};

use super::super::top;
use super::clones::compared;
use super::real_git;
use crate::Said;

const SCRIPT: &str = "\
a init -q -b main
put @/a/kept.out kept
put @/a/sub/ok.md clean
put @/a/sub/deep/x.md x
a add -A
a commit -qm one
a ls-tree --name-only HEAD -- ./kept.out
a ls-tree -r --name-only HEAD ./kept.out
a ls-tree -r HEAD ./sub
a ls-tree --name-only HEAD ./sub
a ls-tree --name-only HEAD ./sub/
a ls-tree --name-only HEAD sub/./deep sub/../kept.out sub//ok.md
a ls-tree --name-only HEAD sub/deep/..
a ls-tree --name-only HEAD .
a ls-tree -r --name-only HEAD ./
a ls-tree --name-only HEAD ./none
a ls-tree --name-only HEAD ../out
a ls-tree -d --name-only HEAD
a ls-tree -d --name-only HEAD ./sub
a ls-tree -d --name-only HEAD sub/ kept.out
a ls-tree -d -r --name-only HEAD
a ls-tree -d -r --name-only HEAD ./sub/deep
a/sub ls-tree --name-only HEAD
a/sub ls-tree -r --name-only HEAD
a/sub ls-tree --name-only HEAD ./ok.md ../kept.out
a/sub ls-tree --name-only HEAD ../sub
a/sub/deep ls-tree -r --name-only HEAD ..
a/sub ls-tree --full-tree --name-only HEAD
a/sub ls-tree --full-tree --name-only HEAD ./sub
a ls-tree --name-only HEAD:./sub
a/sub ls-tree --full-tree --name-only HEAD:./deep
a cat-file -t HEAD:./kept.out
a cat-file -t HEAD:./
a cat-file -t HEAD:./sub/../sub
a cat-file -p HEAD:sub/../kept.out
a cat-file -e HEAD:../out
a/sub cat-file -p HEAD:./ok.md
a/sub cat-file -p HEAD:../kept.out
a/sub cat-file -p HEAD:ok.md
a/sub show HEAD:./ok.md
a/sub show :../kept.out
a/sub show :0:./ok.md
a rev-parse HEAD:./kept.out
a rev-parse -q --verify HEAD:./none
a rev-parse -q --verify HEAD:./
a diff --name-only HEAD:./sub HEAD:./sub/deep
a diff --name-only HEAD:./sub..HEAD:./sub/deep
a/sub diff --name-only HEAD:./deep HEAD:../sub
a diff-tree -r --name-only HEAD:./sub HEAD:./sub/deep
a/sub diff-tree -r --name-only HEAD:../sub HEAD:./deep
a diff-tree -r --name-only HEAD:./none HEAD
a grep -l clean HEAD:./sub
a/sub grep -l clean HEAD:../sub
a/sub grep -l clean HEAD
a/sub grep -n clean
a/sub grep -l -z -I -i -F --full-name --untracked -e CLEAN -- .
a/sub grep -l -i -F -e CLEAN -- ..
a/sub grep -l -F -e CLEAN -- .
a/sub grep -c -F -e clean HEAD -- ../sub/ok.md
a/sub grep -l kept HEAD
a/sub grep -l kept HEAD -- ../kept.out
a/sub ls-files
a/sub ls-files ../kept.out
a grep -l clean HEAD:./none
a merge-tree --write-tree --merge-base=HEAD:./sub HEAD:./sub HEAD:../out
a commit-tree HEAD:./none -m none
a/sub/deep checkout HEAD:../ -- none.md
a checkout HEAD:./sub -- ok.md
a status --porcelain
a read-tree HEAD:./none
a read-tree HEAD:./sub
a ls-files
a/sub read-tree HEAD:../sub/deep
a ls-files
a read-tree --prefix=./p/ HEAD:sub
a read-tree --prefix=../p/ HEAD:sub
a ls-files
a read-tree --prefix=p/ HEAD:./sub
a ls-files
a read-tree HEAD
put @/a/new.md new
put @/a/sub/new.md new
a/sub clean -fdq
a status --porcelain
a/sub clean -fdq ../new.md
a status --porcelain
a/sub checkout-index -a --prefix=out/
a status --porcelain --untracked-files=all
a clean -fdq
a status --porcelain
a check-attr merge -- ../out
a/sub blame --line-porcelain -- ./none.md
a/sub blame --line-porcelain -- ../none.md
a update-index --force-remove -- ../out
a/sub update-index --force-remove -- ./ok.md
a update-index --force-remove -- ./kept.out
a ls-files";

// Would fail were a path compared as it is written, or read from the top wherever it is asked.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_path_with_a_dot_is_read_as_the_real_git_reads_it() {
    compared(SCRIPT);
}

// The lists on stdin, the lines a file is blamed for and the rows put in the index, each with a path that opens `./`.
fn asked(
    init: &dyn Fn(&str, &[&str]) -> Said,
    run: &dyn Fn(&mut Command, &str) -> Output,
) -> Vec<(bool, String)> {
    let at = top("dotted");
    assert!(init(&at, &["init", "-q", "-b", "main"]).ok());
    let git = |dir: &str, words: &str, input: &str| {
        let mut cmd = Command::new("git");
        cmd.args(["-C", &format!("{}/{dir}", *at)]);
        cmd.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
        let done = run(cmd.args(words.split(' ')), input);
        let text = String::from_utf8_lossy(&done.stdout).into_owned();
        (done.status.success(), text)
    };
    std::fs::create_dir_all(format!("{}/sub", *at)).unwrap();
    std::fs::write(format!("{}/sub/ok.md", *at), "clean\n").unwrap();
    std::fs::write(format!("{}/.gitattributes", *at), "sub/ok.md merge=union\n").unwrap();
    git("", "add -A", "");
    git("", "commit -qm one", "");
    let id = git("", "rev-parse HEAD:./sub/ok.md", "").1;
    let id = id.trim_end();
    let asks = "HEAD:./ok.md\nHEAD:ok.md\nHEAD:../sub/ok.md\nHEAD:./none\n";
    let mut said = vec![
        git("sub", "cat-file --batch", asks),
        git("sub", "cat-file --batch-check", asks),
        git("sub", "cat-file --batch-check=%(objectname)", asks),
    ];
    for path in ["ok.md", "./ok.md", "../sub/ok.md"] {
        let blame = format!("blame --line-porcelain -- {path}");
        let (ok, blamed) = git("sub", &blame, "");
        let line = blamed.lines().find(|l| l.starts_with('\t')).unwrap();
        said.push((ok, line.to_owned()));
        said.push(git("sub", &format!("check-attr merge -- {path}"), ""));
    }
    // a commit made of a directory's files, and a merge of two directories, each told by what it holds
    let listed = |id: &str| git("", &format!("ls-tree -r --name-only {}", id.trim_end()), "");
    let made = git("sub", "commit-tree HEAD:./ -m sub", "").1;
    said.push(listed(&made));
    let made = git("", "commit-tree HEAD:./sub -m sub", "").1;
    said.push(listed(&made));
    let merge = "merge-tree --write-tree --merge-base=HEAD:./ HEAD:./ HEAD:../";
    said.push(listed(&git("sub", merge, "").1));
    let by_id = |path: &str| format!("update-index --add --cacheinfo 100644,{id},{path}");
    said.push(git("", &by_id("./dot.md"), ""));
    said.push(git("", &by_id("sub/../up.md"), ""));
    said.push(git("", &by_id("plain.md"), ""));
    let rows = format!("100644 {id}\t./dot.md\n100644 {id}\tsub/../up.md\n100644 {id}\trow.md\n");
    said.push(git("", "update-index --index-info", &rows));
    let rows = rows.replace('\n', "\0");
    let rows = rows.replace("row.md", "nul.md");
    said.push(git("", "update-index -z --index-info", &rows));
    let files = git("", "ls-files", "");
    let held = ".gitattributes\nnul.md\nplain.md\nrow.md\nsub/ok.md\n";
    assert_eq!(files.1, held);
    // paths on stdin, from the directory below: one taken as it stands on disk, one written out of the index
    let put = "update-index -z --add --remove --stdin";
    let write = "checkout-index -q -u -z --stdin";
    std::fs::write(format!("{}/sub/new.md", *at), "new\n").unwrap();
    said.push(git("sub", put, "./new.md\0../row.md\0"));
    said.push(git("sub", put, "../../out.md\0"));
    said.push(git("", "ls-files", ""));
    // an unmerged path, named from the directory asked in
    let stage = format!("100644 {id} 2\tsub/two.md\n");
    said.push(git("", "update-index --index-info", &stage));
    said.push(git("sub", "ls-files -u", ""));
    std::fs::remove_file(format!("{}/sub/new.md", *at)).unwrap();
    said.push(git("sub", write, "./new.md\0"));
    said.push(git("sub", write, "../../out.md\0"));
    let written = std::fs::read_to_string(format!("{}/sub/new.md", *at));
    said.push((true, written.unwrap()));
    said
}

// Would fail were such a path held in the index under the name it was written by.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_dotted_path_on_stdin_or_put_in_the_index_is_read_as_the_real_git_reads_it() {
    let real = asked(&real_git, &|cmd, input| {
        karo_os::spawn::fed(cmd, input.to_owned()).unwrap()
    });
    let held = asked(&crate::run, &|cmd, input| {
        crate::output(cmd, input).unwrap()
    });
    assert_eq!(held, real);
}
