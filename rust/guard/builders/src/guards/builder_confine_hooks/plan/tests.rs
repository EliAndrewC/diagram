// `plan.rs`: which calls read a plan file - the Read tool, the Grep tool's content search, a shell reader's file operand - and which name
// one without reading it (a pattern, a sed script, a write, a heredoc, git).

use serde_json::json;

use super::{is_plan, read, served};
use karo_os::tempdir::TempDir;

fn bash(cmd: &str) -> Vec<String> {
    read("Bash", &json!({ "command": cmd }))
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_file_is_plan_md_plan_done_md_or_one_under_archive_plan_done() {
    assert!(is_plan("specs/open/features/472-x/plan.md"));
    assert!(is_plan("/c/specs/open/features/472-x/plan-done.md"));
    assert!(is_plan(
        "specs/open/features/451-x/archive/plan-done/part-3.md"
    ));
    assert!(!is_plan("specs/open/features/472-x/tasks.md"));
    assert!(!is_plan(".tooling/templates/plan-template.md"));
    assert!(!is_plan("specs/open/features/472-x/myplan.md.bak"));
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn the_read_tool_reads_a_plan_file_whole_or_in_part() {
    let p = "/nowhere/specs/open/features/472-x/plan.md";
    assert_eq!(read("Read", &json!({"file_path": p})), vec![p]);
    // a limit off review-tier builder (no git directory reads the default, develop-to-main) is still a read
    assert_eq!(
        read("Read", &json!({"file_path": p, "offset": 9, "limit": 40})),
        vec![p]
    );
    assert!(read(
        "Read",
        &json!({"file_path": "/nowhere/specs/open/features/472-x/tasks.md"})
    )
    .is_empty());
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn the_grep_tool_reads_a_plan_file_only_for_its_content() {
    let p = "specs/open/features/472-x/plan.md";
    let content = json!({"pattern": "T23", "path": p, "output_mode": "content"});
    assert_eq!(read("Grep", &content), vec![p]);
    let glob =
        json!({"pattern": "T23", "path": "specs", "glob": "plan.md", "output_mode": "content"});
    assert_eq!(read("Grep", &glob), vec!["specs/*/plan.md"]);
    // the files that match, or their counts, carry no plan line
    assert!(read("Grep", &json!({"pattern": "T23", "path": p})).is_empty());
    assert!(read("Glob", &json!({"pattern": "**/plan.md"})).is_empty());
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_shell_reader_s_file_operand_is_a_read() {
    let p = "specs/open/features/472-x/plan.md";
    for cmd in [
        format!("grep -n T23 {p}"),
        format!("grep -rn -A 3 'T23 ' {p} | head"),
        format!("grep -e T23 -e T24 {p}"),
        format!("rg -n T23 -- {p}"),
        format!("cd /c && sed -n '100,160p' {p}"),
        format!("sed -n -e 1,5p {p}"),
        format!("awk 'NR>=430 && NR<=520' {p}"),
        format!("awk -F: -v x=1 '{{print}}' {p}"),
        format!("cat {p}"),
        format!("head -n 40 {p}"),
        format!("timeout 5 tail -c 3000 {p}"),
        format!("tail {p}"),
        format!("tail -n +100 {p}"),
        format!("head -6 {p}"),
        format!("grep -n -A 20 '^### T23' {p}"),
        format!("grep -n '^### T23' {p} | head; grep -n T23 {p}"),
        format!("L=1 grep -in x \"{p}\""),
        // a count with a suffix is not small
        format!("head -n 2K {p}"),
    ] {
        assert_eq!(bash(&cmd), vec![p], "{cmd}");
    }
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn naming_a_plan_file_without_reading_it_is_no_read() {
    for cmd in [
        "make plan-section T=T23 F=472",
        "make plan-section T=T23 | grep -n Approach",
        "git diff -- specs/open/features/472-x/plan.md | grep -n plan.md",
        "git log -p specs/open/features/472-x/plan.md",
        "grep -rn 'plan.md' rust/guard/src",
        "grep -rln plan.md rust/",
        "sed -n '/plan.md/p' notes.txt",
        "sed -i 's/a/b/' specs/open/features/472-x/plan.md",
        "sed --in-place=.bak 's/a/b/' specs/open/features/472-x/plan.md",
        "awk -f prog.awk notes.txt",
        // a few lines or bytes of its end or start: the shape of a file a hand-in or a filing touched
        "timeout 5 tail -c 300 specs/open/features/1-x/plan.md",
        "tail -3 specs/open/features/1-x/plan.md | cut -c1-80",
        "tail -n 5 specs/open/features/1-x/plan.md",
        "head --bytes=1000 specs/open/features/1-x/plan.md",
        "tail --lines=3 specs/open/features/1-x/plan.md",
        // its headings alone, no line under them
        "grep -nE '^### T(326|327|329) ' specs/open/features/1-x/plan.md",
        "grep -n -e '^## ' -e '^### T1' specs/open/features/1-x/plan.md",
        "grep -c '^<<<<<<<' specs/open/features/1-x/plan.md",
        "grep -oE '^### T[0-9]+' specs/open/features/1-x/plan.md",
        "grep --files-with-matches T1 specs/open/features/1-x/plan.md",
        "rg -q T1 specs/open/features/1-x/plan.md",
        "cat > t.rs <<'EOF'\nlet p = \"specs/open/features/1-x/plan.md\";\ncat specs/open/features/1-x/plan.md\nEOF",
        "python3 -c 'open(\"specs/open/features/1-x/plan.md\").read()'",
        "ls specs/open/features/472-x/plan.md",
        "echo plan",
        "VAR=1",
        // an assignment alone, no program, though it names a plan
        "VAR=plan",
        "",
    ] {
        assert!(bash(cmd).is_empty(), "{cmd}");
    }
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn plan_section_serves_its_own_feature_s_plan_where_a_heading_opens_with_its_task() {
    let dir = TempDir::new("guard-plan-served");
    let home = dir.path();
    let put = |rel: &str, text: &str| {
        let f = home.join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    put(
        "specs/open/features/470-x/plan.md",
        "# Plan\n\n### T09 (another's)\n",
    );
    put("specs/open/features/470-x/plan-done.md", "### T05 (why)\n");
    put(
        "specs/open/features/470-x/archive/plan-done/001-T1-T9.md",
        "### T06 Approach\n",
    );
    put("specs/open/features/451-x/plan.md", "### T06 (why)\n");
    let own = "specs/open/features/470-x/plan.md";
    // its task's heading in the archive, a bundle's every task, by relative and absolute path
    assert!(served(own, home, "470", &["T06"]));
    assert!(served(
        &home.join(own).display().to_string(),
        home,
        "470",
        &["T07", "T05"]
    ));
    // no heading of its tasks; another feature's plan; a feature with no directory
    assert!(!served(own, home, "470", &["T07"]));
    assert!(!served(
        "specs/open/features/451-x/plan.md",
        home,
        "470",
        &["T06"]
    ));
    assert!(!served(own, home, "999", &["T06"]));
    // moved to the new layout: served by the path it stands at, another feature's still not
    let open = home.join("specs/open/features");
    std::fs::create_dir_all(&open).unwrap();
    for f in ["470-x", "451-x"] {
        std::fs::rename(home.join("specs/open/features").join(f), open.join(f)).unwrap();
    }
    let own = "specs/open/features/470-x/plan.md";
    assert!(served(own, home, "470", &["T06"]));
    assert!(!served(own, home, "470", &["T07"]));
    let other = "specs/open/features/451-x/plan.md";
    assert!(!served(other, home, "470", &["T06"]));
}

// Catches a grep taken for headings alone because its pattern opens `^#`, though a branch of its alternation matches any line: each
// top-level branch must open `^#`, a group's `|` inside one branch.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_heading_grep_s_every_alternative_must_open_at_a_heading() {
    let p = "specs/open/features/481-x/plan.md";
    for cmd in [
        format!(r#"grep -n "^### D20\|^### D21\|^- \*\*D20\|D20\b.*:" {p} | head -5"#),
        format!("grep -nE '^### T1 |T1 ' {p}"),
        format!("grep -n -e '^## ' -e 'T1' {p}"),
    ] {
        assert_eq!(bash(&cmd), vec![p], "{cmd}");
    }
    for cmd in [
        format!(r"grep -n '^### D20\|^### D21' {p}"),
        format!("grep -nE '^### T(1|2) |^## Notes' {p}"),
        format!(r"grep -n '^### T\(1\|2\) ' {p}"),
        format!("grep -nE '^### T[|]' {p}"),
    ] {
        assert!(bash(&cmd).is_empty(), "{cmd}");
    }
}

// A glob reads plan.md's matching lines without naming it, and a recursive search of the feature's directory, or of `specs/`, reads them as
// well: each is a read of the plan file it reaches.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_glob_or_a_recursive_search_of_a_spec_directory_reads_its_plan() {
    for (cmd, file) in [
        (
            r#"grep -rn "NOT enforced" specs/open/features/481-x/*.md | head"#,
            "specs/open/features/481-x/*.md",
        ),
        ("cat specs/*/plan.md", "specs/*/plan.md"),
        (
            "sed -n 1,9p specs/open/features/481-x/plan*",
            "specs/open/features/481-x/plan*",
        ),
        (
            "grep -rn x specs/open/features/481-x/",
            "specs/open/features/481-x/**",
        ),
        // the new layout: a feature's directory, its archive, and a folder of features as the spec root is
        (
            "grep -rn x specs/open/features/481-x/",
            "specs/open/features/481-x/**",
        ),
        (
            "grep -rn x specs/closed/features/481-x/archive/plan-done",
            "specs/closed/features/481-x/archive/plan-done/*",
        ),
        ("grep -rn x specs/open/features", "specs/*/**"),
        (
            "grep -rn x specs/open/features/481-x/*",
            "specs/open/features/481-x/*/**",
        ),
        (
            "grep -Rn x /c/specs/open/features/481-x",
            "/c/specs/open/features/481-x/**",
        ),
        ("grep --recursive -n x specs", "specs/*/**"),
        (
            "rg -n x specs/open/features/481-x",
            "specs/open/features/481-x/**",
        ),
        // its archive, or the archive's plan-done, by a recursive search
        (
            "grep -rn x specs/open/features/481-x/archive",
            "specs/open/features/481-x/archive/plan-done/*",
        ),
        (
            "grep -rn x specs/open/features/481-x/archive/plan-done",
            "specs/open/features/481-x/archive/plan-done/*",
        ),
        (
            "rg x /c/specs/open/features/481-x/archive/",
            "/c/specs/open/features/481-x/archive/plan-done/*",
        ),
    ] {
        assert_eq!(bash(cmd), vec![file], "{cmd}");
    }
    for cmd in [
        "grep -n x specs/open/features/481-x/*.rs",
        "cat specs/open/features/481-x/t*.md",
        // no recursion, a search of the whole tree, another directory, a list of files alone
        "grep -n x specs/open/features/481-x",
        "grep -rn x .",
        "grep -rn x rust/guard specs/open/features/481-x/tasks.md",
        "grep -rln x specs/",
        "grep -n x specs/open/features/481-x/archive",
        "grep -rn x specs/open/features/481-x/notes/plan-done",
    ] {
        assert!(bash(cmd).is_empty(), "{cmd}");
    }
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn the_grep_tool_s_search_of_a_spec_directory_reads_its_plan() {
    let grep = |path: &str, glob: &str| {
        read(
            "Grep",
            &json!({"pattern": "x", "path": path, "glob": glob, "output_mode": "content"}),
        )
    };
    assert_eq!(
        grep("specs/open/features/481-x", ""),
        vec!["specs/open/features/481-x/**"]
    );
    assert_eq!(grep("/c/specs/", "*.md"), vec!["/c/specs/*/**"]);
    assert_eq!(grep("specs", "plan.md"), vec!["specs/*/plan.md"]);
    assert!(grep("specs/open/features/481-x", "*.rs").is_empty());
    assert!(grep("rust", "").is_empty());
    // its archive, or the archive's plan-done, where the glob, if any, takes an archived plan file
    let archived = vec!["specs/open/features/481-x/archive/plan-done/*"];
    assert_eq!(grep("specs/open/features/481-x/archive", ""), archived);
    assert_eq!(
        grep("specs/open/features/481-x/archive/plan-done", "*.md"),
        archived
    );
    assert!(grep("specs/open/features/481-x/archive", "*.rs").is_empty());
    // a glob naming one archived file, or any other that does not rule out `.md`
    for glob in [
        "013-*",
        "*T17*",
        "013-T1-T9.md",
        "*.m?",
        "*.{rs,md}",
        "*.{md}",
        "!*.rs",
        "{013.md",
    ] {
        let got = grep("specs/open/features/481-x/archive/plan-done", glob);
        assert_eq!(got, archived, "{glob}");
    }
    for glob in ["*.rs", "*.md.bak", "notes.txt", "*.{rs,toml}", "!*.md"] {
        let got = grep("specs/open/features/481-x/archive/plan-done", glob);
        assert!(got.is_empty(), "{glob}");
    }
    // a path no spec directory, the glob naming a plan file: that glob read
    assert_eq!(
        grep("rust", "specs/open/features/481-x/plan.md"),
        vec!["specs/open/features/481-x/plan.md"]
    );
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn plan_section_serves_a_glob_that_reaches_its_own_feature_s_plan() {
    let dir = TempDir::new("guard-plan-served-glob");
    let home = dir.path();
    std::fs::create_dir_all(home.join("specs/open/features/470-x/archive/plan-done")).unwrap();
    for rel in ["plan.md", "archive/plan-done/001-T6.md"] {
        std::fs::write(
            home.join("specs/open/features/470-x").join(rel),
            "### T06 (why)\n",
        )
        .unwrap();
    }
    for path in [
        "specs/*/plan.md",
        "specs/open/features/470-x/*.md",
        "specs/47?-*/plan*",
    ] {
        assert!(served(path, home, "470", &["T06"]), "{path}");
    }
    assert!(!served(
        "specs/open/features/451-*/plan.md",
        home,
        "470",
        &["T06"]
    ));
    assert!(!served("specs/*", home, "470", &["T06"]));
    // a recursive search's archive reach, served as its other plan reads
    assert!(served(
        "specs/open/features/470-x/archive/plan-done/*",
        home,
        "470",
        &["T06"]
    ));
}

// A plan rolled over into `plan/` parts: a part is a plan file, a search of the parts' directory reaches it, and plan-section serves a task
// whose heading stands in a listed part.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_rolled_over_plan_s_part_is_a_plan_file_served_where_its_task_s_heading_stands() {
    assert!(is_plan("specs/open/features/477-x/plan/01-t01-to-t31.md"));
    assert!(is_plan("/c/specs/open/features/477-x/plan/*.md"));
    assert!(!is_plan("specs/open/features/477-x/plan/notes.txt"));
    assert!(!is_plan("docs/plan/01-x.md"));
    let p = "specs/open/features/477-x/plan";
    assert_eq!(bash(&format!("grep -rn T01 {p}")), vec![format!("{p}/*")]);
    let dir = TempDir::new("guard-plan-parts-served");
    let home = dir.path();
    let put = |rel: &str, text: &str| {
        let f = home.join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    let list = format!(
        "# Plan\n\n{}\n- `plan/01-t01.md`\n{}\n\n### T09 (why)\n",
        karo_records::features::archive::plan_parts::MARK,
        karo_records::features::archive::plan_parts::END
    );
    put("specs/open/features/477-x/plan.md", &list);
    put(
        "specs/open/features/477-x/plan/01-t01.md",
        "<!-- Part 1 -->\n\n### T01 (why)\n",
    );
    let part = "specs/open/features/477-x/plan/01-t01.md";
    assert!(served(part, home, "477", &["T01"]));
    assert!(!served(part, home, "477", &["T02"]));
}

// A plan file holding no task's section - plan.md where it is only the parts' map, a design part - is read freely, as plan-section prints
// nothing of it; a section, a stub among them, and a search reaching one stay refused.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_file_with_no_task_section_is_read_freely_and_a_section_is_not() {
    let dir = TempDir::new("guard-plan-map");
    let home = dir.path();
    for (rel, text) in [
        ("plan.md", "# Plan\n\n## Parts\n\n- T01 is in plan/02.md\n"),
        ("plan/01-design.md", "## Design\n\n### D1 - the map (T01)\n"),
        ("plan/02.md", "### T01 (<why: the finding>)\n"),
        ("archive/plan-done/001-T2.md", "### T02 (why)\n"),
    ] {
        let f = home.join("specs/open/features/477-x").join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    }
    let refused = |path: &str| served(path, home, "477", &["T01"]);
    for free in [
        "plan.md",
        "./plan.md",
        "plan/01-design.md",
        "plan/*design*",
        "plan-done.md",
    ] {
        assert!(!refused(&format!("specs/open/features/477-x/{free}")),);
    }
    for held in ["plan/02.md", "plan/*", "archive/plan-done/*", "**", "*/**"] {
        assert!(refused(&format!("specs/open/features/477-x/{held}")),);
    }
    assert!(refused("specs/*/**"));
}
