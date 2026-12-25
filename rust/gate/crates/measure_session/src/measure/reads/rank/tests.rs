// The pieces of `measure reads --rank`; its whole run on a projects directory is `reads/tests.rs`'s.

use serde_json::json;

use super::*;

#[test]
fn a_path_is_made_repository_relative() {
    assert_eq!(norm("/diagram/docs/a.md"), "docs/a.md");
    assert_eq!(norm("/diagram/.worktrees/b1/docs/a.md"), "docs/a.md");
    assert_eq!(norm("/diagram/.clones/diagram-x/docs/a.md"), "docs/a.md");
    assert_eq!(
        norm("/tmp/l7r-check/1/MANIFEST.md"),
        "/tmp/l7r-check/1/MANIFEST.md"
    );
}

#[test]
fn each_call_names_the_files_it_reads() {
    let t = |tool: &str, input: Value| targets(tool, &input);
    assert_eq!(t("Read", json!({"file_path": "/diagram/a.md"})), ["a.md"]);
    assert!(t("Read", json!({"file_path": "a.rs"})).is_empty());
    assert_eq!(
        t("Grep", json!({"path": "docs", "glob": "x/b.md"})),
        ["x/b.md"]
    );
    assert!(t("Grep", json!({"path": "docs", "glob": "*.md"})).is_empty());
    assert_eq!(
        t("Bash", json!({"command": "make plan-section T=T1"})),
        [PLAN_SECTION]
    );
    // each file a reader names, once and in order, a quoted one and a redirect's too; a file named with no reader is not read
    assert_eq!(
        t(
            "Bash",
            json!({"command": "grep -n x b.md a.md 'b.md' > out.md"})
        ),
        ["a.md", "b.md", "out.md"]
    );
    assert!(t("Bash", json!({"command": "ls a.md"})).is_empty());
    assert!(t("Write", json!({"file_path": "a.md"})).is_empty());
}

#[test]
fn the_agent_type_is_the_meta_files_or_a_builders() {
    let dir = crate::checks::scratch("rank-kinds");
    let sub = dir.join("subagents");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("a.meta.json"), r#"{"agentType":"builder"}"#).unwrap();
    std::fs::write(sub.join("b.meta.json"), r#"{"agentType":"Explore"}"#).unwrap();
    assert_eq!(
        kind_of(&sub.join("a.jsonl"), "BUILDER-BRIEF 1 T1"),
        "builder"
    );
    assert_eq!(
        kind_of(&sub.join("b.jsonl"), "BUILDER-BRIEF 1 T1"),
        "builder(Explore)"
    );
    assert_eq!(kind_of(&sub.join("b.jsonl"), "look"), "Explore");
    assert_eq!(kind_of(&sub.join("c.jsonl"), "look"), "?");
    assert_eq!(kind_of(&dir.join("s.jsonl"), "look"), "session");
}

#[test]
fn a_files_lines_are_read_once_from_the_root_or_its_own_path() {
    let dir = crate::checks::scratch("rank-lines");
    std::fs::write(dir.join("a.md"), "one line\n").unwrap();
    let mut lines = Lines::new(&dir);
    assert!(lines.of("a.md").unwrap().contains(&hash("one line")));
    let abs = dir.join("a.md").display().to_string();
    assert!(Lines::new(Path::new("/nowhere")).of(&abs).is_some());
    assert!(lines.of("missing.md").is_none() && lines.cache.len() == 2);
    // a Read is never line-matched; a Bash of a file unknown counts its whole share
    let read = shares("not in it\n", vec!["a.md".to_owned()], "Read", &mut lines);
    assert_eq!((read[0].1, read[0].2), (10, 10));
    let gone = shares(
        "abcd",
        vec!["missing.md".to_owned(), "a.md".to_owned()],
        "Bash",
        &mut lines,
    );
    assert_eq!((gone[0].1, gone[0].2, gone[1].1), (2, 2, 0));
}

#[test]
fn an_attachment_counts_only_as_nested_memory() {
    let a = |v: Value| attachment(&v);
    assert_eq!(
        a(
            json!({"attachment": {"type": "nested_memory", "path": "/diagram/x/CLAUDE.md", "content": "abc"}})
        ),
        Some(("x/CLAUDE.md".to_owned(), "abc".to_owned()))
    );
    assert_eq!(
        a(json!({"attachment": {"type": "nested_memory"}})),
        Some((String::new(), String::new()))
    );
    assert_eq!(a(json!({"attachment": {"type": "todo"}})), None);
    assert_eq!(a(json!({"type": "attachment"})), None);
}

#[test]
fn an_unreadable_transcript_and_an_empty_window() {
    let w = Window {
        since: "2026-12-01".to_owned(),
        until: "2026-12-02".to_owned(),
    };
    let (mut lines, mut tally) = (Lines::new(Path::new("/nowhere")), Tally::default());
    scan(Path::new("/nowhere/x.jsonl"), &w, &mut lines, &mut tally);
    assert_eq!(tally.scanned, 0);
    let out = report(&tally, &w, Path::new("/nowhere"), 10, 5);
    let empty =
        out.contains("0 transcripts") && out.contains("| folder CLAUDE.md files | 0 | 0 | 0 | 0 |");
    assert!(empty, "{out}");
}

#[test]
fn the_command_line_refuses_a_bad_window_or_number() {
    let run = |words: &[&str]| {
        let mut v = vec![
            "--rank".to_owned(),
            "--projects".to_owned(),
            "/nowhere".to_owned(),
        ];
        v.extend(words.iter().map(|s| (*s).to_owned()));
        super::super::cli(&v, Path::new("/nowhere"))
    };
    let ok = [
        "--since",
        "2026-12-01T00:00:00Z",
        "--until",
        "2026-12-02T00:00:00Z",
    ];
    assert_eq!(run(&ok).code, 0);
    assert_eq!(
        run(&["--since", "2026-12-01T00:00:00Z", "--until", "soon"]).code,
        2
    );
    assert_eq!(run(&[&ok[..], &["--over", "x"]].concat()).code, 2);
    assert_eq!(run(&[&ok[..], &["--top", "x"]].concat()).code, 2);
}

// Catches a class that counts a feature's file in one layout alone, or one deeper in the feature.
#[test]
fn a_features_files_are_classed_alike_in_either_layout() {
    let classes = |path: &str| -> Vec<&str> {
        CLASSES
            .iter()
            .filter(|(_, pattern)| re(&pattern.concat()).is_match(path).unwrap())
            .map(|(name, _)| *name)
            .collect()
    };
    for home in ["specs/", "specs/open/features/", "specs/closed/features/"] {
        for (file, class) in [
            ("tasks.md", "a feature's tasks.md"),
            ("tasks/01-a.md", "a feature's tasks.md"),
            ("plan.md", "a feature's plan.md read directly"),
            ("spec.md", "a feature's spec.md"),
            ("request.md", "a feature's request.md"),
        ] {
            assert_eq!(classes(&format!("{home}1-x/{file}")), [class], "{home}");
        }
        assert!(classes(&format!("{home}1-x/deeper/plan.md")).is_empty());
    }
}
