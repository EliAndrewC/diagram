// `make slot-tell` over fixture lines, a fixture repository and a scratch one: the reading, the join's tables, the contents of a commit
// and the replay's reasons, each figure worked by hand beside it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use super::contents::{closure, manifest, normpath, of, Deps};
use super::join::{kind, named, reason};
use super::replay::{heads, report as replay, Git, Repo};
use super::{cli, compiled, join, read, secs, stamp, tells, waited, Line, Tally, Trees};

fn holds(out: &str, want: &str) {
    assert!(out.contains(want), "wanted {want:?} in:\n{out}");
}

// A line at `a` seconds lasting `secs`, its `t0` written as 1970's.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a test's small whole seconds"
)]
fn line(step: &str, a: f64, secs: f64, krate: &str) -> Line {
    Line {
        step: step.to_owned(),
        t0: format!(
            "1970-01-01T00:{:02}:{:02}Z",
            (a / 60.0) as u32,
            (a % 60.0) as u32
        ),
        a,
        b: a + secs,
        crates: if krate.is_empty() {
            vec![]
        } else {
            vec![krate.to_owned()]
        },
        ..Line::default()
    }
}

fn tell(a: f64, code: i64, krate: &str, wide: &[&str]) -> Line {
    Line {
        code: Some(code),
        wide: wide.iter().map(|w| (*w).to_owned()).collect(),
        ..line("slot-tell", a, 0.0, krate)
    }
}

fn built(step: &str, a: f64, secs: f64, krate: &str, n: Option<i64>, code: i64) -> Line {
    Line {
        compiled: n,
        code: Some(code),
        ..line(step, a, secs, krate)
    }
}

#[test]
fn the_lines_are_read_from_the_pool_trees_in_the_window() {
    let ok = r#"{"ev":"Phase","step":"build","t0":"1970-01-01T00:01:40Z","t1":"1970-01-01T00:01:50Z","clone":"/d/.worktrees/b1","code":0,"compiled":1,"crates":["rust/a"],"wide":["x: y"],"make":"rust-test"}"#;
    let early = ok.replace("00:01:40", "00:00:10");
    let lane = ok.replace("/b1\"", "/lane\"");
    let unnumbered = ok.replace("/b1\"", "/bx\"");
    let other = ok.replace("\"build\"", "\"lint\"");
    let named = ok.replace(r#""ev":"Phase""#, r#""ev":"Other","x":"Phase""#);
    let second = ok.replace("00:01:40", "00:01:30");
    let log = [
        ok.to_owned(),
        early,
        lane,
        unnumbered,
        other,
        named,
        "{\"Phase\" /.worktrees/b1".to_owned(),
        second,
    ]
    .join("\n");
    let trees = read(&[log], (60.0, 3600.0));
    let b1 = &trees["b1"];
    assert_eq!(trees.len(), 1);
    assert_eq!(b1.iter().map(|l| l.a).collect::<Vec<_>>(), [90.0, 100.0]);
    let l = &b1[1];
    assert_eq!((l.b, l.code, l.compiled), (110.0, Some(0), Some(1)));
    assert_eq!(
        (l.crates.clone(), l.wide.clone(), l.make.as_str()),
        (
            vec!["rust/a".to_owned()],
            vec!["x: y".to_owned()],
            "rust-test"
        )
    );
}

#[test]
fn the_helpers_hold() {
    assert_eq!(
        [None, Some(0), Some(1), Some(2), Some(9)].map(compiled),
        [
            "compiled ?",
            "compiled 0",
            "compiled 1",
            "compiled 2+",
            "compiled 2+"
        ]
    );
    assert_eq!(stamp("2026-12-20T09:10:54Z", 19), "12-20T09:10:54");
    assert_eq!(stamp("x", 19), "x");
    assert_eq!([-0.2, 0.0, 2.6, -3.0].map(secs), ["0", "0", "3", "-3"]);
    let r = built("build", 100.0, 10.0, "rust/a", Some(1), 0);
    assert!(tells(&tell(97.5, 1, "rust/a", &[]), &r));
    assert!(!tells(&tell(97.0, 1, "rust/a", &[]), &r));
    assert!(!tells(&tell(100.0, 1, "rust/b", &[]), &r));
    // waits inside the span, a second's slack each side: 99-101 and 109-111 count, 98-101 and 105-112 do not
    let w = [(99.0, 2.0), (109.0, 2.0), (98.0, 3.0), (105.0, 7.0)]
        .map(|(a, s)| line("slot-wait", a, s, ""));
    assert!((waited(&w, &r) - 4.0).abs() < 1e-9);
    assert_eq!(
        reason("rust/a: its sources moved"),
        Some("its sources moved")
    );
    assert_eq!(reason("2 more"), None);
    assert_eq!(kind("serde = \"1\": a file's time"), "a dependency line");
    assert_eq!(kind("rust/a: its sources moved"), "a path crate");
    assert_eq!(kind(".cargo/config.toml: moved"), ".cargo/config.toml");
    assert_eq!(kind("no record"), "no record");
    let ws = |w: &[&str]| named(&w.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>());
    assert_eq!(
        (
            ws(&[]),
            ws(&["a", "b"]),
            ws(&["a", "3 more"]),
            ws(&["x more"])
        ),
        (0, 2, 4, 0)
    );
    let mut t = Tally::default();
    t.add(&["b"], 60.0);
    t.add(&["a"], 0.0);
    t.add(&["a"], 30.0);
    assert_eq!(
        t.table(false),
        "     2      0 min  a\n     1      1 min  b\n"
    );
    assert_eq!(
        t.table(true),
        "     1      1 min  b\n     2      0 min  a\n"
    );
    assert_eq!(t.sum(|k| k[0] == "a"), (2, 30.0));
}

// b1's lines, worked: J1 told short, compiled 0; J2 told short, compiled 3 in 60 s with a 10 s wait (own 50 s); J3 a check told
// wide on two reasons and `2 more` (4 entries), compiled 1 with a 3 s wait; J4 told wide with no wide field; J5 told wide on an
// entry with no reason; J6 compiled ? with no telling (left out); J7 told wide, compiled ?; a pre-warm between, set aside; a
// two-crate build, left out.
fn join_lines() -> Trees {
    let wide = [
        "rust/gate/crates/a: its sources moved",
        "serde = \"1\": a file's time",
        "2 more",
    ];
    let ev = vec![
        tell(100.0, 0, "rust/x", &[]),
        built("build", 100.0, 10.0, "rust/x", Some(0), 0),
        tell(200.0, 0, "rust/x", &[]),
        built("build", 200.0, 60.0, "rust/x", Some(3), 0),
        line("slot-wait", 205.0, 10.0, ""),
        tell(300.0, 1, "rust/x", &wide),
        line("prewarm", 300.5, 1.0, "rust/x"),
        built("check", 301.0, 10.0, "rust/x", Some(1), 0),
        line("slot-wait", 302.0, 3.0, ""),
        Line {
            make: "rust-test".to_owned(),
            ..tell(400.0, 1, "rust/x", &[])
        },
        built("build", 400.0, 10.0, "rust/x", Some(1), 0),
        tell(500.0, 1, "rust/x", &["no record"]),
        built("build", 500.0, 10.0, "rust/x", Some(1), 0),
        built("build", 600.0, 10.0, "rust/x", None, 0),
        tell(700.0, 1, "rust/x", &[]),
        built("build", 700.0, 10.0, "rust/x", None, 0),
        Line {
            crates: vec!["rust/x".to_owned(), "rust/y".to_owned()],
            ..built("build", 800.0, 1.0, "", Some(2), 0)
        },
    ];
    Trees::from([("b1".to_owned(), ev)])
}

#[test]
fn the_join_counts_each_telling_and_why() {
    let out = join::report(&join_lines(), (0.0, 3600.0));
    holds(&out, "window 1.00 h, pool trees 1\n");
    holds(&out, "     1      0 min  build | told short | compiled 0\n");
    holds(
        &out,
        "     1      0 min  build | told short | compiled 2+\n",
    );
    holds(&out, "     2      0 min  build | told wide | compiled 1\n");
    holds(&out, "     1      0 min  build | told wide | compiled ?\n");
    holds(&out, "     1      0 min  check | told wide | compiled 1\n");
    holds(&out, "told wide, compiled one: 3, 0 min; per hour 3.0, ");
    holds(
        &out,
        "of them with no wide field: 1\n   01-01T00:06 b1 build rust-test\n",
    );
    holds(
        &out,
        "     1      0 min  check | a file's time + its sources moved\n",
    );
    holds(&out, "     1      0 min  build | \n");
    holds(
        &out,
        "     1      0 min  check | its sources moved | a path crate\n",
    );
    holds(&out, "     1      0 min  build | - | no record\n");
    holds(&out, "(entries: builds): 1: 1, 4: 1\n--- told short, compiled over one crate: 1\n   01-01T00:03:20 b1 rust/x 3 50\n");
    holds(
        &out,
        &format!(
            "   01-01T00:05:01 b1 check rust/x [{}] 3\n",
            "rust/gate/crates/a: its sources moved; serde = \"1\": a file's time; 2 more"
        ),
    );
}

#[test]
fn a_manifest_names_its_path_crates_and_lines() {
    assert_eq!(normpath("rust/gate/crates/b/../a"), "rust/gate/crates/a");
    assert_eq!(normpath("./a//b/./c"), "a/b/c");
    assert_eq!(normpath("../x"), "../x");
    let text = "[package]\nname = \"b\"\npath = \"nothing\"\n# a = { path = \"../c\" }\n\n[dependencies]\na = { path = \"../a\", features = [\"x\"] }\nme = { path = \".\" }\nserde = \"1\"\n[dev-dependencies]\nt = { path = \"../t\" }\n";
    let d = manifest(text, "rust/b");
    let set = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<BTreeSet<_>>();
    assert_eq!(d.normal, set(&["rust/a"]));
    assert_eq!(d.all, set(&["rust/a", "rust/t"]));
    assert_eq!(
        d.lines,
        set(&["a = { features = [\"x\"] }", "me = { }", "serde = \"1\""])
    );
    assert_eq!(d.all_lines.len(), 4);
    let deps: HashMap<String, std::rc::Rc<Deps>> = [
        ("rust/b".to_owned(), d.into()),
        (
            "rust/a".to_owned(),
            manifest("[dependencies]\nc = { path = \"../c\" }\n", "rust/a").into(),
        ),
        (
            "rust/c".to_owned(),
            manifest("[dependencies]\nb = { path = \"../b\" }\n", "rust/c").into(),
        ),
    ]
    .into();
    assert_eq!(
        closure(&deps, "rust/b", true),
        set(&["rust/a", "rust/b", "rust/c"])
    );
    assert_eq!(
        closure(&deps, "rust/a", false),
        set(&["rust/a", "rust/b", "rust/c"])
    );
    assert!(closure(&deps, "rust/none", false).is_empty());
}

#[test]
fn a_commit_keys_each_crate_and_the_workspace() {
    let files = |w: &str, a: &str| {
        [
            ("rust/Cargo.toml", w),
            ("rust/a/Cargo.toml", "ma"),
            ("rust/a/src/x/lib.rs", a),
            ("rust/README.md", "r"),
            ("clippy.toml", "c"),
        ]
        .map(|(p, h)| (p.to_owned(), h.to_owned()))
        .to_vec()
    };
    let mut asked = Vec::new();
    let one = of(&files("w1", "a1"), |b, d| {
        asked.push((b.to_owned(), d.to_owned()));
        Deps::default().into()
    });
    assert_eq!(asked, [("ma".to_owned(), "rust/a".to_owned())]);
    assert_eq!(one.manifests.keys().collect::<Vec<_>>(), ["rust/a"]);
    assert_eq!(one.crates.len(), 1);
    let two = of(&files("w1", "a2"), |_, _| Deps::default().into());
    let three = of(&files("w2", "a1"), |_, _| Deps::default().into());
    assert_eq!(one.base, two.base);
    assert_ne!(one.crates["rust/a"], two.crates["rust/a"]);
    assert_ne!(one.base, three.base);
    assert_eq!(one.crates["rust/a"], three.crates["rust/a"]);
}

#[test]
fn the_window_starts_at_the_last_move_before_it() {
    let m = |xs: &[(f64, &str)]| {
        xs.iter()
            .map(|(t, h)| (*t, (*h).to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        heads(m(&[(10.0, "c0"), (50.0, "c1"), (300.0, "c2")]), 100.0),
        m(&[(50.0, "c1"), (300.0, "c2")])
    );
    assert_eq!(
        heads(m(&[(300.0, "c2"), (10.0, "c0")]), 100.0),
        m(&[(10.0, "c0"), (300.0, "c2")])
    );
    assert_eq!(heads(m(&[(10.0, "c0")]), 100.0), m(&[(10.0, "c0")]));
}

// A fixture repository: b1's HEAD c0 (10 s, before the window), c1 (50 s), c2 (300 s, a's file moved), c3 (500 s, b's manifest's
// blob moved, its text the same), c4 (700 s, the workspace's Cargo.toml moved), c5 (800 s, c3's files again) and c6 (900 s, c4's);
// b3's first move after its lines; b2 has none.
#[derive(Default)]
struct Fake {
    asked: RefCell<Vec<String>>,
    blobs: RefCell<Vec<String>>,
}

const A: &str = "rust/gate/crates/a";
const B: &str = "rust/gate/crates/b";
const B_TEXT: &str = "[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\nserde = \"1\"\n[dev-dependencies]\nt = { path = \"../t\" }\n";

impl Repo for Fake {
    fn moves(&self, tree: &str) -> Option<Vec<(f64, String)>> {
        let m = |xs: &[(f64, &str)]| xs.iter().map(|(t, h)| (*t, (*h).to_owned())).collect();
        match tree {
            "b1" => Some(m(&[
                (10.0, "c0"),
                (50.0, "c1"),
                (300.0, "c2"),
                (500.0, "c3"),
                (700.0, "c4"),
                (800.0, "c5"),
                (900.0, "c6"),
            ])),
            "b3" => Some(m(&[(2000.0, "c1")])),
            _ => None,
        }
    }

    fn files(&self, commit: &str) -> Vec<(String, String)> {
        self.asked.borrow_mut().push(commit.to_owned());
        let (w, a, mb) = match commit {
            "c1" => ("w1", "a1", "mb1"),
            "c2" => ("w1", "a2", "mb1"),
            "c3" | "c5" => ("w1", "a2", "mb2"),
            _ => ("w2", "a2", "mb2"),
        };
        [
            ("rust/Cargo.toml", w),
            (&format!("{A}/Cargo.toml"), "ma"),
            (&format!("{A}/src/lib.rs"), a),
            (&format!("{B}/Cargo.toml"), mb),
            (&format!("{B}/src/lib.rs"), "b"),
        ]
        .map(|(p, h)| (p.to_owned(), h.to_owned()))
        .to_vec()
    }

    fn blob(&self, id: &str) -> String {
        self.blobs.borrow_mut().push(id.to_owned());
        match id {
            "ma" => "[dependencies]\nserde = \"1\"\n".to_owned(),
            "mb2" => format!("# the same\n{B_TEXT}"),
            _ => B_TEXT.to_owned(),
        }
    }
}

// b1's lines, worked (b's needed crate a; its lines `a = { }`, `serde = "1"`, `t = { }`; a's `serde = "1"`). A reason is the old rule's:
// E1 110 told wide, compiled 2: no record of its own; a's key and every line missing - the new rule wide.
// E2 200 told short, compiled 1 (a 4 s wait): every key stands - short both ways; b marked edited.
// E3 310 told wide, compiled 1: a's files moved at 300 - a dependency, a late; the new rule wide, listed.
// E4 510 told wide, compiled 1: b's manifest blob moved at 500 - its manifest moved; every dependency stands; the new rule short.
// E5 710 a check told wide, compiled 3, red: no record of its own for check; nothing kept.
// E6 730 told wide, compiled 1: the workspace moved at 700 - a workspace file moved; a late, every line missing; listed.
// E7 910 told wide, compiled 1: the workspace moved and back (800, 900) - a file time.
// E8 920 a pre-warm, compiled 1: every key stands - not tallied, b marked edited.
// E9 930 told wide, compiled 1: every key stands - the replay short.
// E10 940 told short, compiled 2: the new rule short, listed as wrongly short.
// Left out: a line of a crate no manifest names, a two-crate build; b3's line before its first move; b2's line (no reflog).
fn replay_lines() -> Trees {
    let mut b1 = Vec::new();
    let mut add = |a: f64, code: i64, step: &str, n: i64, ok: i64| {
        b1.push(tell(a, code, B, &[]));
        b1.push(built(step, a, 10.0, B, Some(n), ok));
    };
    add(110.0, 1, "build", 2, 0);
    add(200.0, 0, "build", 1, 0);
    add(310.0, 1, "build", 1, 0);
    add(510.0, 1, "build", 1, 0);
    add(710.0, 1, "check", 3, 1);
    add(730.0, 1, "build", 1, 0);
    add(910.0, 1, "build", 1, 0);
    add(930.0, 1, "build", 1, 0);
    add(940.0, 0, "build", 2, 0);
    b1.push(line("slot-wait", 201.0, 4.0, ""));
    b1.push(built("prewarm", 920.0, 1.0, B, Some(1), 0));
    b1.push(built(
        "build",
        950.0,
        1.0,
        "rust/gate/crates/zzz",
        Some(1),
        0,
    ));
    b1.push(Line {
        crates: vec![A.to_owned(), B.to_owned()],
        ..built("build", 960.0, 1.0, "", Some(2), 0)
    });
    b1.sort_by(|x, y| x.a.total_cmp(&y.a));
    Trees::from([
        ("b1".to_owned(), b1),
        (
            "b2".to_owned(),
            vec![built("build", 110.0, 1.0, B, Some(1), 0)],
        ),
        (
            "b3".to_owned(),
            vec![
                tell(110.0, 1, B, &[]),
                built("build", 110.0, 1.0, B, Some(1), 0),
            ],
        ),
    ])
}

#[test]
fn the_replay_tells_each_build_both_ways() {
    let fake = Fake::default();
    let out = replay(&replay_lines(), 100.0, &fake);
    assert!(!fake.asked.borrow().contains(&"c0".to_owned()));
    assert_eq!(fake.asked.borrow().len(), 6);
    let mut blobs = fake.blobs.borrow().clone();
    blobs.sort();
    assert_eq!(blobs, ["ma", "mb1", "mb2"]);
    holds(&out, "left out, its tree gone: b2 1 lines\n");
    holds(&out, "     2  told short | replay short\n     1  told wide | replay short\n     6  told wide | replay wide\n");
    for want in [
        "build | a dependency | a dependency does not",
        "build | its manifest moved | every dependency stands",
        "build | a workspace file moved | a dependency does not",
        "build | a file time | a dependency does not",
        "build | none: the replay tells it short | every dependency stands",
    ] {
        holds(&out, &format!("     1      0 min  {want}\n"));
    }
    assert!(!out.contains("no record of its own |"));
    holds(&out, "all 5, 0 min\n");
    holds(
        &out,
        "     1      0 min  build | new rule short | logged 0 | compiled 1\n",
    );
    holds(
        &out,
        "     1      0 min  build | new rule short | logged 0 | compiled 2+\n",
    );
    holds(
        &out,
        "     2      0 min  build | new rule short | logged 1 | compiled 1\n",
    );
    holds(
        &out,
        "     3      0 min  build | new rule wide | logged 1 | compiled 1\n",
    );
    holds(
        &out,
        "     1      0 min  build | new rule wide | logged 1 | compiled 2+\n",
    );
    holds(
        &out,
        "     1      0 min  check | new rule wide | logged 1 | compiled 2+\n",
    );
    holds(&out, "build | new rule short | logged 0 | compiled 2+\n   01-01T00:15:40 b1 rust/gate/crates/b compiled 2 10\n");
    holds(
        &out,
        &format!("   01-01T00:05:10 b1 {B} late [{A}] missing []\n"),
    );
    holds(
        &out,
        &format!("   01-01T00:12:10 b1 {B} late [{A}] missing [a = {{ }}, serde = \"1\"]\n"),
    );
}

// The real git: a scratch repository with a pool tree `b1`, its reflog and its event log.
fn scratch_repo(dir: &Path) -> String {
    let git = |args: &[&str]| {
        let done = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        String::from_utf8_lossy(&done.stdout).trim().to_owned()
    };
    git(&["init", "-q", "-b", "develop"]);
    std::fs::create_dir_all(dir.join(format!("{B}/src"))).unwrap();
    std::fs::create_dir_all(dir.join(format!("{A}/src"))).unwrap();
    std::fs::write(dir.join(format!("{B}/Cargo.toml")), B_TEXT).unwrap();
    std::fs::write(dir.join(format!("{A}/Cargo.toml")), "[package]\n").unwrap();
    std::fs::write(dir.join(format!("{B}/src/lib.rs")), "b").unwrap();
    std::fs::write(dir.join("notes.md"), "n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "one"]);
    let head = git(&["rev-parse", "HEAD"]);
    let logs = dir.join(".git/worktrees/b1/logs");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(
        logs.join("HEAD"),
        format!("0 {head} N <e> 50 +0000\tclone\n"),
    )
    .unwrap();
    std::fs::create_dir_all(dir.join(".git/l7r-events")).unwrap();
    head
}

#[test]
fn git_reads_the_reflog_the_files_and_a_blob() {
    let dir = crate::checks::scratch("slot-tell-git");
    let head = scratch_repo(&dir);
    let g = Git::new(&dir.join(".git"));
    assert_eq!(g.moves("b1"), Some(vec![(50.0, head.clone())]));
    assert_eq!(g.moves("b9"), None);
    let files = g.files(&head);
    let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            format!("{A}/Cargo.toml"),
            format!("{B}/Cargo.toml"),
            format!("{B}/src/lib.rs")
        ]
    );
    assert_eq!(g.blob(&files[1].1), B_TEXT);
    assert_eq!(g.blob("0123456789abcdef"), "");
}

#[test]
fn the_door_reads_the_logs_and_says_how_to_use_it() {
    let dir = crate::checks::scratch("slot-tell-door");
    scratch_repo(&dir);
    let common = dir.join(".git");
    let lines = [
        format!(
            r#"{{"ev":"Phase","step":"slot-tell","t0":"1970-01-01T00:01:50Z","t1":"1970-01-01T00:01:50Z","clone":"/d/.worktrees/b1","code":1,"crates":["{B}"],"wide":["{A}: its sources moved"]}}"#
        ),
        format!(
            r#"{{"ev":"Phase","step":"build","t0":"1970-01-01T00:01:50Z","t1":"1970-01-01T00:02:00Z","clone":"/d/.worktrees/b1","code":0,"compiled":1,"crates":["{B}"]}}"#
        ),
    ];
    std::fs::write(common.join("l7r-events/499-x.jsonl"), lines.join("\n")).unwrap();
    std::fs::write(common.join("l7r-events/notes.txt"), "x").unwrap();
    let ask = |words: &[&str]| {
        cli(
            &words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>(),
            3600.0,
        )
    };
    let there = common.display().to_string();
    let r = ask(&[
        "--common",
        &there,
        "--from",
        "1970-01-01T00:01:00Z",
        "--replay",
    ]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    holds(
        &r.stdout,
        "     1      0 min  build | told wide | compiled 1\n",
    );
    holds(
        &r.stdout,
        "     1      0 min  build | no record of its own | a dependency does not\n",
    );
    let plain = ask(&["--common", &there, "--from", "1970-01-01T00:01:00Z"]);
    assert!(!plain.stdout.contains("== the replay"));
    holds(&plain.stdout, "window 0.98 h");
    // no --from: the day before --to
    holds(
        &ask(&["--common", &there, "--to", "1970-01-02T01:00:00Z"]).stdout,
        "window 24.00 h, pool trees 0",
    );
    for bad in [
        vec!["--nope"],
        vec!["--common", &there],
        vec![
            "--common",
            &there,
            "--from",
            "1970-01-01T00:02:00Z",
            "--to",
            "1970-01-01T00:01:00Z",
        ],
        vec!["--common", "/nowhere", "--from", "1970-01-01T00:01:00Z"],
    ] {
        let r = ask(&bad);
        assert_eq!(r.code, 2, "{bad:?}");
        holds(&r.stderr, "usage: l7r-gate measure slot-tell");
    }
}

// A line cut short is passed over, its neighbors read.
#[test]
fn a_line_that_is_no_json_is_passed_over() {
    let cut = "{\"ev\": \"Phase\", \"clone\": \"/diagram/.worktrees/b1".to_owned();
    assert!(read(&[cut], (0.0, 1.0)).is_empty());
}
