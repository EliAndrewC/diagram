// A baseline's row pruned by a close-out: in scope for the ident's own citing files, a moved one's too.

use super::*;

// A conversion's new citation forces the citation baseline's row of that setting out (`check process-idents` refuses a cited
// setting still listed, its fix `--prune`), so a baseline change made of row removals alone, each row's file citing the ident at
// the commit, is the conversion's own. A row of a file not citing it, or a row added, is refused.
#[test]
fn the_baseline_s_pruned_rows_of_the_ident_s_citing_files_are_in_scope() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    std::fs::create_dir_all(root.join("docs/process/X_Y")).unwrap();
    std::fs::create_dir_all(root.join("rust/gate/crates/process_checks")).unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("docs/process/X_Y/why.md"), "a\n").unwrap();
    std::fs::write(root.join("rust/w.rs"), "const CEIL: u64 = 5;\n").unwrap();
    std::fs::write(root.join("rust/o.rs"), "const OTHER: u64 = 5;\n").unwrap();
    let baseline = "rust/gate/crates/process_checks/process-citation-baseline.jsonl";
    let w = r#"{"file":"rust/w.rs","name":"CEIL","kind":"const","init":"5"}"#;
    let o = r#"{"file":"rust/o.rs","name":"OTHER","kind":"const","init":"5"}"#;
    std::fs::write(root.join(baseline), format!("{w}\n{o}\n")).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    std::fs::write(
        root.join("rust/w.rs"),
        "// PROCESS: `X_Y`\nconst CEIL: u64 = 5;\n",
    )
    .unwrap();
    std::fs::write(root.join(baseline), format!("{o}\n")).unwrap();
    git(&root, &["commit", "-qam", "375 T06: X_Y converted"]);
    assert_eq!(refusals(&root, &dir, "T06", "X_Y"), Vec::<String>::new());
    // a row of a file that cites no X_Y pruned too, and a row added: neither is the conversion's prune
    git(&root, &["checkout", "-q", "--detach", "develop"]);
    std::fs::write(
        root.join("rust/w.rs"),
        "// PROCESS: `X_Y`\nconst CEIL: u64 = 5;\n",
    )
    .unwrap();
    std::fs::write(root.join(baseline), "").unwrap();
    git(&root, &["commit", "-qam", "375 T07: X_Y converted"]);
    std::fs::write(root.join(baseline), "{\"file\":\"rust/n.rs\"}\n").unwrap();
    git(&root, &["commit", "-qam", "375 T08: X_Y converted"]);
    for (task, row) in [("T07", o), ("T08", "{\"file\":\"rust/n.rs\"}")] {
        let got = refusals(&root, &dir, task, "X_Y");
        let ok = got.len() == 1
            && got[0].starts_with(&format!("{baseline} changes more than the prune's removal"))
            && got[0].contains(row);
        assert!(ok, "{got:?}");
    }
    // the baseline by a name it had before is held to the same rule
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    git(
        &root,
        &["mv", baseline, ".settings/process-citation-baseline.jsonl"],
    );
    git(&root, &["commit", "-qm", "moved"]);
    let moved = root.join(".settings/process-citation-baseline.jsonl");
    std::fs::write(moved, "{\"file\":\"rust/m.rs\"}\n").unwrap();
    git(&root, &["commit", "-qam", "375 T09: X_Y converted"]);
    let got = refusals(&root, &dir, "T09", "X_Y");
    let held = |w: &String| w.contains("changes more than the prune's removal");
    assert!(got.iter().any(held), "{got:?}");
}

// A removed row naming a file gone at the commit is the prune's where a setting of its name and initializer stands cited under the
// ident in another file there. One whose moved setting cites another ident is refused, though its file cites the ident elsewhere,
// as is a changed initializer.
#[test]
fn a_pruned_row_of_a_moved_file_is_read_where_its_setting_stands_now() {
    let baseline = "rust/gate/crates/process_checks/process-citation-baseline.jsonl";
    let declared = vec!["rust/new/w.rs".to_owned(), "gone.rs".to_owned()];
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &declared,
    };
    // each case writes its marker `CITES:`, so this file holds no citation of its own for the real tree's check to read
    let check = |kind: &str, name: &str, init: &str, text: &str| {
        let row =
            serde_json::json!({"file": "rust/old/w.rs", "name": name, "kind": kind, "init": init});
        let at = |p: &str| (p == "rust/new/w.rs").then(|| text.replace("CITES", "PROCESS"));
        out_of_scope(&section(baseline, &[], &[&row.to_string()]), &scope, &at)
    };
    for (kind, name, init, text) in [
        ("rust", "HEAD_LINES", "40", "// CITES: `X_Y.head`\n// more words\n#[allow(x)]\npub const HEAD_LINES: usize = 40;\n"),
        ("rust", "run.STEP", "[1, 2]", "fn run() {\n    // CITES: X_Y\n    static STEP: [u8; 2] = [\n        1, // one\n        2\n    ];\n}\n"),
        ("rust", "N", "4", "const N: u8 = 4; // CITES: X_Y\n"),
        ("knob", "WAIT", "30", "# CITES: X_Y\nexport WAIT=30\n"),
        ("knob", "WAIT", "30", "# CITES: X_Y\nWAIT ?= 30 # seconds\n"),
        ("default", "WAIT", "30", "# CITES: X_Y\nsleep \"${WAIT:-30}\"\n"),
    ] {
        let got = check(kind, name, init, text);
        assert!(got.is_empty(), "{text}: {got:?}");
    }
    for (kind, init, text) in [
        // the moved setting cites another ident, its file the ident elsewhere
        (
            "rust",
            "40",
            "// CITES: X_Y\nfn f() {}\n\n// CITES: Z_W\nconst WAIT: usize = 40;\n",
        ),
        ("rust", "40", "// CITES: X_Y\nconst WAIT: usize = 41;\n"),
        ("rust", "40", "// CITES: X_Y\nconst WAIT: usize = 400;\n"),
        ("rust", "40", "// CITES: X_Y\nconst MY_WAIT: usize = 40;\n"),
        ("rust", "40", "// CITES: X_Y\nf(WAIT);\n"),
        ("knob", "30", "# CITES: X_Y\nWAIT=300\n"),
        ("knob", "30", "# CITES: X_Y\necho $WAIT\n"),
        ("default", "30", "# CITES: X_Y\nsleep ${WAIT:-31}\n"),
        ("checklist", "30", "# CITES: X_Y\nWAIT=30\n"),
    ] {
        let got = check(kind, "WAIT", init, text);
        let ok = got.len() == 1 && got[0].contains("changes more than the prune's removal");
        assert!(ok, "{text}: {got:?}");
    }
}

// The same end to end: the file moved before the conversion, its setting then cited and its stale row pruned in the task's commit.
#[test]
fn a_moved_file_s_pruned_row_passes_the_close_out_of_the_commit() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let baseline = "rust/gate/crates/process_checks/process-citation-baseline.jsonl";
    let row = r#"{"file":"rust/old.rs","name":"CEIL","kind":"rust","init":"5"}"#;
    for d in ["rust/gate/crates/process_checks", "rust/new"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(root.join("rust/new/w.rs"), "const CEIL: u64 = 5;\n").unwrap();
    std::fs::write(root.join(baseline), format!("{row}\n")).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    for (task, ident, refused) in [("T06", "X_Y", 0), ("T07", "Z_W", 2)] {
        git(&root, &["checkout", "-q", "--detach", "develop"]);
        let cited = format!("// PROCESS: {ident}\nconst CEIL: u64 = 5;\n");
        std::fs::write(root.join("rust/new/w.rs"), cited).unwrap();
        std::fs::write(root.join(baseline), "").unwrap();
        git(
            &root,
            &["commit", "-qam", &format!("375 {task}: X_Y converted")],
        );
        let got = refusals(&root, &dir, task, "X_Y");
        assert_eq!(got.len(), refused, "{ident}: {got:?}");
    }
}

// A binary change of the baseline is no prune; a blank removed line is passed over; another ident's refs.json with no regeneration
// asked is refused, the task's own in scope by path.
#[test]
fn a_binary_baseline_is_no_prune_and_a_blank_line_is_passed_over() {
    // these paths read no file: one reader for them all, asked once here so its line is reached
    let none = |_: &str| None;
    assert_eq!(none("x"), None);
    let scope = Scope {
        ident: "X_Y",
        feature: "485-f",
        declared: &[],
    };
    let baseline = "rust/gate/crates/process_checks/process-citation-baseline.jsonl";
    let binary = format!(
        "diff --git a/{baseline} b/{baseline}\nBinary files a/{baseline} and b/{baseline} differ\n"
    );
    let got = out_of_scope(&binary, &scope, &none);
    let ok = got.len() == 1 && got[0].contains("(`a binary change`)");
    assert!(ok, "{got:?}");
    assert!(out_of_scope(&section(baseline, &[], &["  "]), &scope, &none).is_empty());
    assert!(out_of_scope(
        &section("docs/process/X_Y/refs.json", &["x"], &[]),
        &scope,
        &none
    )
    .is_empty());
    let got = out_of_scope(
        &section("docs/process/Z/refs.json", &["x"], &[]),
        &scope,
        &none,
    );
    assert!(got.len() == 1 && got[0].contains("IDENT=Z"), "{got:?}");
}
