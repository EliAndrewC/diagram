// The sixth script: the questions a report asks of a history (491 T67) - commits given their dates, each form of a zone and none, a window
// of them, how many, a merge's change of its first parent, commits and files named on stdin -, asked of the real git and of the one in
// memory. The ids of commits differ between the two, so each is read by its place in the history.

use std::path::Path;
use std::process::Command;

use super::super::top;
use crate::{output, run};

// Each commit's date, as `GIT_COMMITTER_DATE` gives it. `%cI` is asked of the last two alone: the git in memory keeps a commit's
// second, not its zone, and shows each in UTC.
const DATES: [&str; 5] = [
    "2026-11-01T08:00:00Z",
    "2026-11-01T11:00:15-04:00",
    "2026-11-02T01:30:00+0530",
    "@1793700000 +0000",
    "2026-11-04T00:00:00Z",
];

const ASKS: &str = "log --format=%ct|%s
log -2 --format=%cI|%s
log --format=%p|%s
log -2 --format=%s
log -20 --format=%s
log --until=2026-11-01T15:00:15Z --format=%s
log --until=2026-11-01T15:00:14+0000 --format=%s
log --until=@1793700000 --format=%s
log --until=bad --format=%s
log --since=2026-11-01T15:00:15Z --format=%s
log --since=2026-11-01T15:00:16+0000 --format=%s
log --since=@1793700000_+0000 --format=%s
log --all --max-age=1793700000 --format=%s
log --first-parent --diff-merges=first-parent -p -U0 --no-color --no-renames --reverse --format=@@%ct -- a.md
log --first-parent --diff-merges=first-parent --name-only --format=%s
show -U0 --format=%s HEAD~1
show -U0 --format=%s empty
show --first-parent -p --format=%s HEAD
rev-parse --verify light
tag light
branch --show-current";

// Every answer of the repository at a new directory, in memory where `held`.
fn told(held: bool) -> Vec<(i32, String)> {
    let at = top(if held { "logs-held" } else { "logs-real" });
    let git = |date: &str, words: &[&str], input: &str| {
        let mut cmd = Command::new("git");
        cmd.args(["-C", &at, "-c", "user.name=t", "-c", "user.email=t@t"])
            .args(words)
            .env("GIT_COMMITTER_DATE", date)
            .env("GIT_AUTHOR_DATE", date);
        let done = match held {
            true => output(&cmd, input).unwrap(),
            false => karo_os::spawn::fed(&mut cmd, input.to_owned()).unwrap(),
        };
        let out = String::from_utf8(done.stdout).unwrap();
        (done.status.code().unwrap(), out.trim_end().to_owned())
    };
    if held {
        run(&at, &["init", "-q", "-b", "work"]);
    } else {
        git(DATES[0], &["init", "-q", "-b", "work"], "");
    }
    let write = |path: &str, text: &str| std::fs::write(Path::new(&*at).join(path), text).unwrap();
    let commit = |date: &str, words: &[&str]| {
        git(date, &["add", "-A"], "");
        assert_eq!(git(date, words, "").0, 0, "{words:?}");
    };
    write("a.md", "one\ntwo\n");
    commit(DATES[0], &["commit", "-qm", "first"]);
    git(DATES[0], &["tag", "light"], "");
    write("a.md", "one\n2\n");
    commit(DATES[1], &["commit", "-qm", "second"]);
    git(DATES[1], &["checkout", "-q", "-b", "side", "light"], "");
    write("b.md", "b\n");
    commit(DATES[2], &["commit", "-qm", "aside"]);
    git(DATES[2], &["checkout", "-q", "work"], "");
    commit(
        DATES[3],
        &["commit", "-q", "--allow-empty", "-m", "nothing"],
    );
    git(DATES[3], &["tag", "empty"], "");
    commit(
        DATES[4],
        &["merge", "-q", "--no-ff", "-m", "joined", "side"],
    );

    let mut said: Vec<(i32, String)> = Vec::new();
    for ask in ASKS.lines() {
        let words: Vec<String> = ask.split(' ').map(|w| w.replace('_', " ")).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        said.push(git(DATES[4], &words, ""));
    }
    let ids = git(DATES[4], &["log", "--reverse", "--format=%H"], "").1;
    let ids: Vec<&str> = ids.lines().collect();
    let none = "1".repeat(40);
    let named = [ids[2], &none, ids[0], ids[2], ids[4]].join("\n");
    let log = [
        "log",
        "--no-walk=unsorted",
        "--ignore-missing",
        "--stdin",
        "--format=%H%x00%P%x00%s",
    ];
    said.push(git(DATES[4], &log, &named));
    // the same with each one's files counted, all of them there
    let counts = [
        "log",
        "--no-walk=unsorted",
        "--stdin",
        "--numstat",
        "--format=%s%n%H",
    ];
    let there = [ids[2], ids[0], ids[2], ids[4]].join("\n");
    said.push(git(DATES[4], &counts, &there));
    let files = "HEAD:a.md\nHEAD:none.md\nlight:a.md\n";
    said.push(git(DATES[4], &["cat-file", "--batch-check"], files));
    // the files as they stand kept by their ids, which are then read
    write("a.md", "kept\n");
    let kept = git(
        DATES[4],
        &["hash-object", "-w", "--stdin-paths"],
        "a.md\nb.md",
    );
    let first = kept.1.lines().next().unwrap().to_owned();
    said.push(git(DATES[4], &["cat-file", "-p", &first], ""));
    said.push(kept);
    let missing = ["hash-object", "-w", "--stdin-paths"];
    said.push((git(DATES[4], &missing, "none.md").0, String::new()));
    for (_, text) in &mut said {
        for (n, id) in ids.iter().enumerate() {
            *text = text
                .replace(id, &format!("<{n}>"))
                .replace(&id[..7], &format!("<{n}>"));
        }
    }
    said
}

// `text` with no line that says a patch's modes and ids, which the git in memory leaves out.
fn plain(text: &str) -> String {
    let kept = text
        .lines()
        .filter(|l| !l.starts_with("index ") && !l.starts_with("new file mode "));
    kept.collect::<Vec<_>>().join("\n")
}

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_answers_a_report_s_history_as_the_real_git_does() {
    let (real, held) = (told(false), told(true));
    let asked = ASKS.lines().chain(["stdin"; 6]);
    let mut apart = String::new();
    for ((ask, theirs), ours) in asked.zip(&real).zip(&held) {
        let same = (ours.0, plain(&ours.1)) == (theirs.0, plain(&theirs.1));
        apart += &if same {
            String::new()
        } else {
            format!("{ask}\n  held {ours:?}\n  real {theirs:?}\n")
        };
    }
    assert_eq!(apart, "");
    assert_eq!(held.len(), ASKS.lines().count() + 6);
}

// A file moved in each way that git words apart: whole or with a line more, under another directory, one directory down or up, and to a
// name that shares nothing, and a picture beside them; its row in a commit's counts on both.
// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_counts_a_moved_file_as_the_real_git_does() {
    let moves = [
        ("specs/open/t/a.md", "specs/closed/t/a.md", ""),
        ("d/b.md", "d/closed/b.md", ""),
        ("d/deep/e/c.md", "d/e/c.md", "one more\n"),
        ("top.md", "other.txt", ""),
        ("x/y/f.md", "x/y/g.md", "one more\n"),
        ("p.md", "q/p.md", ""),
        ("m/a.md", "n/a.md", ""),
    ];
    let told = |held: bool| {
        let top = top(if held { "moves-held" } else { "moves-real" });
        let at = Path::new(top.as_str());
        let git = |words: &[&str]| {
            let words = [&["-c", "user.name=t", "-c", "user.email=t@t"], words].concat();
            if held {
                return run(&top, &words).out;
            }
            let mut real = Command::new("git");
            let said = real.arg("-C").arg(at).args(&words).output().unwrap();
            assert!(said.status.success(), "{words:?}: {said:?}");
            String::from_utf8(said.stdout).unwrap()
        };
        git(&["init", "-q"]);
        let put = |path: &str, text: &str| {
            std::fs::create_dir_all(at.join(path).parent().unwrap()).unwrap();
            std::fs::write(at.join(path), text).unwrap();
        };
        // each file's lines are its own, so that no other is taken for it
        let text = |n: usize| {
            (0..9)
                .map(|l| format!("file {n} line {l}\n"))
                .collect::<String>()
        };
        for (n, (old, _, _)) in moves.iter().enumerate() {
            put(old, &text(n));
        }
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "one"]);
        for (n, (old, new, more)) in moves.iter().enumerate() {
            std::fs::remove_file(at.join(old)).unwrap();
            put(new, &(text(n) + more));
        }
        put("picture.png", "\0\u{1}\0");
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "two"]);
        let said = git(&[
            "log",
            "--no-walk=unsorted",
            "--format=%s",
            "--numstat",
            "HEAD",
        ]);
        said.trim_end().to_owned()
    };
    let real = told(false);
    assert!(
        real.contains("0\t0\tspecs/{open => closed}/t/a.md"),
        "{real}"
    );
    assert_eq!(told(true), real);
}
