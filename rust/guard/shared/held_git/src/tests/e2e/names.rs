// A file's name as each command prints it, held to the real git's: quoted by default, and plain where the asker turns that off.

use std::path::Path;
use std::process::Command;

use super::top;
use crate::output;

const NAMES: [&str; 4] = ["d/é ü.md", "plain.md", "a b.md", "q\"\\\t\u{1}.md"];

// Each asked with a tree of [`NAMES`] committed twice, changed on disk, a file staged and one untracked beside them.
const ASKED: &str = "diff --name-only
diff --name-only -z
diff --name-status
diff --numstat
diff --stat
diff -U0
diff --cached --name-status
diff --raw --no-abbrev --no-renames HEAD~1 HEAD
diff-tree -r --no-commit-id --name-only HEAD
diff-tree -r --no-commit-id --name-status -M HEAD
show --name-only --format= HEAD
log --name-only --format=%s
log --numstat --format=%s
ls-files
ls-files -z
ls-files -s
ls-files --others --exclude-standard
ls-tree -r --name-only HEAD
ls-tree -r HEAD
ls-tree -r -z --name-only HEAD
status --porcelain
status --porcelain -z
grep -l two HEAD
grep -n two
grep -l -z two
check-attr merge -- d/é.md";

// `how` asked of a repository of the real git's or of one in memory: what each of [`ASKED`] prints.
fn answers(real: bool, options: &[&str], given: Option<&str>) -> Vec<String> {
    let at = top("names");
    let git = |words: &[&str]| {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(at.as_str()).args(options);
        cmd.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
        cmd.args(words).env_remove("GIT_CONFIG_PARAMETERS");
        if let Some(given) = given {
            cmd.env("GIT_CONFIG_PARAMETERS", given);
        }
        let done = match real {
            true => cmd.output().unwrap(),
            false => output(&cmd, "").unwrap(),
        };
        assert!(done.status.success(), "{words:?}: {done:?}");
        String::from_utf8(done.stdout).unwrap()
    };
    if real {
        git(&["init", "-q", "-b", "main"]);
    } else {
        crate::run(&at, &["init", "-q", "-b", "main"]);
    }
    let write = |name: &str, text: &str| {
        let file = Path::new(at.as_str()).join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    for text in ["one\n", "two\n", "two\nthree\n"] {
        NAMES.iter().for_each(|n| write(n, text));
        if text != "two\nthree\n" {
            git(&["add", "-A"]);
            git(&["commit", "-qm", "names"]);
        }
    }
    write("staged/ß.md", "staged\n");
    git(&["add", "staged"]);
    write("new ø.md", "new\n");
    let asked = ASKED.lines();
    let asked = asked.map(|l| format!("{l}\n{}", git(&l.split(' ').collect::<Vec<_>>())));
    // a patch's `index` line, which the one in memory leaves out, and the blank line it puts between two patches
    let kept = |s: String| {
        let lines = s.lines();
        let lines = lines.filter(|l| !l.is_empty() && !l.starts_with("index "));
        lines.collect::<Vec<_>>().join("\n")
    };
    asked.map(kept).collect()
}

// Catches a name printed plain where git quotes it, which hides a reader that takes the quoted text as a path, and one quoted where
// the asker turned that off, by `-c` or by its environment.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_name_is_printed_as_the_real_git_prints_it() {
    let off = "'core.quotepath'='false'";
    let quoted = answers(false, &[], None);
    for (held, real) in quoted.iter().zip(answers(true, &[], None)) {
        assert_eq!(*held, real);
    }
    assert!(quoted[0].contains("\"d/\\303\\251 \\303\\274.md\""));
    let plain = answers(false, &["-c", "core.quotePath=false"], None);
    assert_eq!(plain, answers(true, &["-c", "core.quotePath=false"], None));
    assert!(plain[0].contains("\nd/é ü.md"));
    assert_eq!(answers(false, &[], Some(off)), plain);
    assert_eq!(answers(true, &[], Some(off)), plain);
    // the command's own word goes before its environment's
    let on = ["-c", "core.quotePath=true"];
    assert_eq!(answers(false, &on, Some(off)), quoted);
    assert_eq!(answers(true, &on, Some(off)), quoted);
}

// A merge's stages, a renamed file's two names and the repository's own setting.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_stop_and_a_rename_are_named_in_quotes_too() {
    let answers = |real: bool| {
        let at = top("names-stop");
        let git = |words: &str| {
            let mut cmd = Command::new("git");
            cmd.arg("-C").arg(at.as_str());
            cmd.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
            cmd.args(words.split(' '))
                .env_remove("GIT_CONFIG_PARAMETERS");
            let done = match real {
                true => cmd.output().unwrap(),
                false => output(&cmd, "").unwrap(),
            };
            String::from_utf8(done.stdout).unwrap()
        };
        if real {
            git("init -q -b main");
        } else {
            crate::run(&at, &["init", "-q", "-b", "main"]);
        }
        let write = |text: &str| std::fs::write(Path::new(at.as_str()).join("é.md"), text).unwrap();
        for (branch, text) in [("base", "1\n"), ("side", "2\n"), ("main", "3\n")] {
            match branch {
                "side" => git("checkout -q -b side"),
                "main" => git("checkout -q main"),
                _ => String::new(),
            };
            write(text);
            git("add -A");
            git(&format!("commit -qm {branch}"));
        }
        let tree = git("merge-tree --write-tree --no-messages main side");
        let mut out = vec![tree.split_once('\n').unwrap().1.to_owned()];
        git("mv é.md ü.md");
        out.push(git("status --porcelain"));
        out.push(git("diff --cached --name-status"));
        git("config core.quotePath false");
        out.push(git("status --porcelain"));
        git("reset -q --hard");
        git("merge -q side");
        out.push(git("ls-files -u"));
        out
    };
    let held = answers(false);
    assert_eq!(held, answers(true));
    assert_eq!(held[1], "R  \"\\303\\251.md\" -> \"\\303\\274.md\"\n");
    assert_eq!(held[3], "R  é.md -> ü.md\n");
}
