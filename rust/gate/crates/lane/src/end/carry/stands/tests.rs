//! 468 T265: a fix-up hunk `staging` already holds at its place, read from the three texts and from a repository.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, repo};

use super::{at, hunks, narrowed, unheld, whole, Hunk};

/// Lines `a..=b` numbered, one a line.
fn lines(a: usize, b: usize) -> String {
    (a..=b).map(|i| i.to_string() + "\n").collect()
}

/// The hunks of `a` to `b`, as `git diff -U0` reads them (in a scratch repository's object store).
fn diff(a: &str, b: &str) -> Vec<Hunk> {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-carry-stands-diff");
    let p = dir.path();
    git(p, &["init", "-q"]);
    std::fs::write(p.join("a"), a).unwrap();
    std::fs::write(p.join("b"), b).unwrap();
    let (from, to) = (
        git(p, &["hash-object", "-w", "a"]),
        git(p, &["hash-object", "-w", "b"]),
    );
    let out = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(p)
            .args(["diff", "-U0", &from, &to]),
    )
    .unwrap();
    hunks(&String::from_utf8_lossy(&out.stdout))
}

/// [`unheld`] over the three texts, each side's hunks from git.
fn left(base: &str, tip: &str, fix: &str) -> Option<String> {
    unheld(base, tip, fix, &diff(base, fix), &diff(base, tip), false)
}

#[test]
fn a_diff_s_hunks_are_read_as_gaps() {
    let got = hunks(
        "diff --git a b\n@@ -3 +3,2 @@ ctx\n-x\n@@ -5,0 +7,4 @@\n@@ -0,0 +1 @@\n@@ -1,2 +0,0 @@\n",
    );
    let h = |old, new| Hunk { old, new };
    assert_eq!(
        got,
        [
            h((2, 3), (2, 4)),
            h((5, 5), (6, 10)),
            h((0, 0), (0, 1)),
            h((0, 2), (0, 0))
        ]
    );
    // a header git never writes is skipped
    assert!(hunks("@@ -x +1 @@\n@@ -1 +y @@\n@@ +1 -1 @@\n@@ -0,1 +1 @@\n").is_empty());
}

#[test]
fn a_base_gap_is_placed_before_or_after_the_other_side_s_lines_there() {
    // base 1..10: lines 3-4 replaced by 3 lines, 2 lines inserted after line 8
    let by = diff(&lines(1, 10), "1\n2\na\nb\nc\n5\n6\n7\n8\nx\ny\n9\n10\n");
    assert_eq!((at(1, &by, true), at(1, &by, false)), (1, 1));
    // inside the replaced lines: the replacement's start or end
    assert_eq!((at(3, &by, true), at(3, &by, false)), (2, 5));
    // at the replaced lines' end, either way past them
    assert_eq!((at(4, &by, true), at(4, &by, false)), (5, 5));
    // at the insertion: before or after its lines
    assert_eq!((at(8, &by, true), at(8, &by, false)), (9, 11));
    assert_eq!(at(10, &by, false), 13);
}

/// Lane-224's shape: the tip laid the fix-up's test before the base's last line, the fix-up after it - held, turned back.
#[test]
fn an_insertion_the_tip_holds_beside_its_place_is_turned_back() {
    let base = "fn a() {\n    x;\n}\n";
    let tip = "fn a() {\n    x;\n    drop(l);\n}\n\nfn t() {\n    y;\n}\n";
    let fix = "fn a() {\n    x;\n}\n\nfn t() {\n    y;\n}\n";
    assert_eq!(left(base, tip, fix).as_deref(), Some(base));
    // the tip lacking it, or holding it only far off, holds nothing at its place
    assert_eq!(left(base, base, fix), None);
    let far = format!("\nfn t() {{\n    y;\n}}\n{}", lines(1, 20));
    let base = format!("{}{base}", lines(1, 20));
    let fix = format!("{}{fix}", lines(1, 20));
    let tip = far + "fn a() {\n    x;\n}\n";
    assert_eq!(left(&base, &tip, &fix), None);
}

#[test]
fn a_hunk_the_base_already_holds_there_or_of_blank_lines_alone_is_carried() {
    // the fix-up adds a second `3` beside the base's own: meant, carried
    assert_eq!(
        left(
            &lines(1, 6),
            "1\n2\n3\n3\n4\n5\n6\n",
            "1\n2\n3\n3\n4\n5\n6\n"
        ),
        None
    );
    // blank lines alone are never read as held
    assert_eq!(
        left(&lines(1, 6), "1\n2\n\n3\n4\n5\n6\n", "1\n2\n3\n\n4\n5\n6\n"),
        None
    );
}

#[test]
fn a_replacement_is_held_only_where_the_tip_no_longer_holds_what_it_removes() {
    let base = lines(1, 10);
    let fix = base.replace("5\n", "five\n");
    // the tip made the same change beside another: held, the base's line given back
    let tip = base.replace("4\n5\n", "four\nfive\n");
    assert_eq!(left(&base, &tip, &fix).as_deref(), Some(base.as_str()));
    // the tip holds `five` near, but `5` still stands: not held
    let tip = base.replace("4\n", "five\n4\n");
    assert_eq!(left(&base, &tip, &fix), None);
}

/// Several hunks, only the held one turned back, the others' lines kept as the fix-up has them.
#[test]
fn only_the_held_hunk_is_turned_back() {
    let base = lines(1, 30);
    let fix = base
        .replace("2\n", "2\nnew\n")
        .replace("20\n", "20\nheld\n")
        .replace("28\n", "28\nlast\n");
    let tip = base.replace("19\n", "19\nheld\n");
    let want = base
        .replace("2\n", "2\nnew\n")
        .replace("28\n", "28\nlast\n");
    assert_eq!(left(&base, &tip, &fix), Some(want));
}

/// A repository with `f.txt` at `base` and `g.txt`, `staging` writing `tip` over it, and a fix-up on the base writing `fix`, adding
/// `new.txt` and deleting `g.txt`: the repository, staging's tip and the fix-up.
fn world(
    tag: &str,
    base: &str,
    tip: &str,
    fix: &str,
) -> (l7r_shared::tempdir::TempDir, String, String) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    commit(p, "g.txt", "g\n");
    commit(p, "f.txt", base);
    let at = git(p, &["rev-parse", "HEAD"]);
    commit(p, "f.txt", tip);
    let tip = git(p, &["rev-parse", "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &at]);
    std::fs::write(p.join("f.txt"), fix).unwrap();
    std::fs::write(p.join("new.txt"), "n\n").unwrap();
    std::fs::remove_file(p.join("g.txt")).unwrap();
    git(p, &["add", "-A"]);
    git(p, &["commit", "-qm", "the fix-up"]);
    let fix = git(p, &["rev-parse", "HEAD"]);
    (dir, tip, fix)
}

#[test]
fn a_delta_is_narrowed_by_its_held_hunks_into_a_commit_on_its_parent() {
    let base = lines(1, 10);
    let fix = base.replace("5\n", "5\nheld\n").replace("9\n", "9\nmine\n");
    let tip = base.replace("4\n", "4\nheld\n");
    let (dir, tip, delta) = world("lane-carry-stands-narrow", &base, &tip, &fix);
    let p: &Path = dir.path();
    let (made, paths) = narrowed(p, &tip, &delta);
    assert_eq!(paths, ["f.txt"]);
    assert_eq!(
        git(p, &["rev-parse", &format!("{made}^")]),
        git(p, &["rev-parse", &format!("{delta}^")])
    );
    assert_eq!(
        git(p, &["show", &format!("{made}:f.txt")]) + "\n",
        base.replace("9\n", "9\nmine\n")
    );
    let names = git(p, &["diff", "--name-status", &format!("{made}^"), &made]);
    assert_eq!(names, "M\tf.txt\nD\tg.txt\nA\tnew.txt");
    // nothing held: the delta itself
    let (same, paths) = narrowed(p, &format!("{delta}^"), &delta);
    assert_eq!((same, paths.len()), (delta.clone(), 0));
    // a delta git cannot read: itself
    assert_eq!(
        narrowed(p, &tip, "nothing"),
        ("nothing".to_owned(), Vec::new())
    );
}

/// [`unheld`] over the three texts of a Rust file (468 T270).
fn left_rs(base: &str, tip: &str, fix: &str) -> Option<String> {
    unheld(base, tip, fix, &diff(base, fix), &diff(base, tip), true)
}

/// 468 T270: in a Rust file, whole items the tip laid anywhere - 4 base lines off and further - are turned back.
#[test]
fn whole_items_the_tip_holds_anywhere_in_a_rust_file_are_turned_back() {
    let item = "\n/// t's doc\n#[test]\nfn t() {\n    y;\n}\n";
    let base = format!("{}fn a() {{\n    x;\n}}\n", lines(1, 20));
    let fix = format!("{base}{item}");
    // laid 4 base lines above the fix-up's place (just past NEAR), and at the top
    for at in ["19\n", "1\n"] {
        let tip = base.replacen(at, &format!("{at}{item}"), 1);
        assert_eq!(left_rs(&base, &tip, &fix).as_deref(), Some(base.as_str()));
        // the same text outside a Rust file is carried (T265's rule alone)
        assert_eq!(left(&base, &tip, &fix), None);
    }
    // the base holding it already: a second copy meant, carried
    let both = format!("{base}{item}");
    assert_eq!(
        left_rs(&both, &format!("{item}{both}"), &format!("{both}{item}")),
        None
    );
    // a hunk that also removes a line is carried
    let tip = base.replacen("1\n", &format!("1\n{item}"), 1);
    let fix = format!("{}{item}", base.replace("    x;\n}\n", "}\n"));
    assert_eq!(left_rs(&base, &tip, &fix), None);
}

/// 468 T272: a hunk inserting several whole items, of which the tip holds only some anywhere, is split by item - each held item
/// turned back, the rest carried.
#[test]
fn a_hunk_s_whole_items_the_tip_holds_are_turned_back_one_by_one() {
    let (t, u) = (
        "\nfn t() {\n    y;\n}\n",
        "\n#[test]\nfn u() {\n    z;\n}\n",
    );
    let base = format!("{}fn a() {{\n    x;\n}}\n", lines(1, 20));
    let fix = format!("{base}{t}{u}");
    for (held, rest) in [(t, u), (u, t)] {
        let tip = base.replacen("1\n", &format!("1\n{held}"), 1);
        let want = format!("{base}{rest}");
        assert_eq!(left_rs(&base, &tip, &fix).as_deref(), Some(want.as_str()));
    }
    // both held: the whole hunk turned back
    let tip = base.replacen("1\n", &format!("1\n{t}{u}"), 1);
    assert_eq!(left_rs(&base, &tip, &fix).as_deref(), Some(base.as_str()));
    // lines that are no whole item are carried beside the held one
    let fix = format!("{base}{t}\nconst C: u8 = 1;\n");
    let tip = base.replacen("1\n", &format!("1\n{t}"), 1);
    let want = format!("{base}\nconst C: u8 = 1;\n");
    assert_eq!(left_rs(&base, &tip, &fix).as_deref(), Some(want.as_str()));
    // a hunk git slid to open on a closing brace is carried whole
    let base = "fn a() {\n    x;\n}\n";
    let fix = "fn a() {\n    x;\n}\n\nfn t() {\n    y;\n}\n";
    let tip = format!("{}fn t() {{\n    y;\n}}\n{base}", lines(1, 20));
    let slid = [Hunk {
        old: (2, 2),
        new: (2, 6),
    }];
    assert_eq!(
        unheld(base, &tip, fix, &slid, &diff(base, &tip), true),
        None
    );
}

#[test]
fn only_whole_items_are_read_as_whole() {
    let w = |s: &str| {
        let v: Vec<&str> = s.split_inclusive('\n').collect();
        whole(&v).map(<[&str]>::concat)
    };
    assert_eq!(
        w("\nfn t() {\n    y;\n}\n\n").as_deref(),
        Some("fn t() {\n    y;\n}\n")
    );
    assert_eq!(
        w("fn a() {}\n\nimpl B {\n    fn c() {}\n}\n").as_deref(),
        Some("fn a() {}\n\nimpl B {\n    fn c() {}\n}\n")
    );
    for not in [
        "\n\n",
        "    fn t() {\n    }\n",
        "}\n\nfn t() {\n    y;\n",
        "}\nfn t() {\n}\n",
        "fn t() {\n    y;\n",
        "fn t() {\n    y; }\n    z;\n",
        "fn t() }\n{\n}\n",
        "fn t() {{\n}\n",
        "let x = 1;\n",
    ] {
        assert_eq!(w(not), None, "{not:?}");
    }
}
