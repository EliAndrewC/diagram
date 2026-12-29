use std::path::Path;

use karo_gate_plan::plan::questions::past_cases::LOG;

use super::super::cli;
use crate::checks::tests::{git, put, repo};

const PAGE: &str = "docs/process/tooling-checklist.md";
const DONE: &str = "specs/closed/standalone-tasks";

// A task's file of the rule `rule`, with `more` in its header, its seventh answer `said`, under a heading that ends `whose`.
fn file(id: &str, rule: &str, more: &str, whose: &str, said: &str) -> String {
    format!("---\nid: {id}\ntitle: a task\ntype: Lane\nrule: {rule}\n{more}---\n\n### {id} Questions: Process change, any work ({PAGE}){whose}\n\n1. **Which?**\n   - **Answer**: `A.one`\n7. **Past?**\n   - **Answer**: {said}\n")
}

// All that stands in `dir` committed at the hour `hour` of 2026-12-01, `develop` moved there and its promotion logged at that time.
fn promoted(dir: &Path, hour: usize) {
    let utc = format!("2026-12-01T{hour:02}:00:00Z");
    git(dir, &["add", "-A"]);
    let tree = git(dir, &["write-tree"]);
    let mut stream = format!(
        "commit refs/heads/develop\ncommitter T <t@t> {} +0000\ndata 1\nx\n",
        1_796_083_200 + 3_600 * hour
    );
    if hour > 1 {
        stream += "from refs/heads/develop^0\n";
    }
    stream += &format!("M 040000 {} \n", tree.trim());
    put(dir, ".git/stream", &stream);
    let took = std::process::Command::new("git")
        .args(["fast-import", "--quiet"])
        .current_dir(dir)
        .stdin(std::fs::File::open(dir.join(".git/stream")).unwrap())
        .status()
        .unwrap();
    assert!(took.success());
    let tip = git(dir, &["rev-parse", "refs/heads/develop"]);
    let log = karo_text::names::lane_dir(&dir.join(".git"));
    std::fs::create_dir_all(&log).unwrap();
    let log = log.join(karo_text::names::LANE_LOG);
    let had = std::fs::read_to_string(&log).unwrap_or_default();
    let line = format!(
        "{{\"utc\":\"{utc}\",\"event\":\"promoted\",\"develop\":\"{}\"}}\n",
        tip.trim()
    );
    std::fs::write(log, had + &line).unwrap();
}

// Would catch a change that said nothing of past cases left out of the count, or one counted that closed before the question stood, was
// withdrawn, is open, only serves a rule, or was only moved since; a task built inside another read as silent; or the refusals miscounted.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted.
#[test]
fn the_changes_since_the_question_stood_are_counted_by_what_they_say() {
    let dir = repo("past-cases");
    let say = |flag: &str| cli(&[flag.to_owned(), dir.to_string_lossy().into_owned()]).stdout;
    let counts = "caught 4 of 5, stopped 0 of 2, by `make x`";
    let closed = |id: &str, rule: &str, more: &str, said: &str| {
        put(
            &dir,
            &format!("{DONE}/{id}.md"),
            &file(id, rule, more, "", said),
        );
    };
    let feature = |at: &str| format!("specs/{at}/features/901-x/tasks/closed/F901.T01.md");
    put(&dir, PAGE, "# six questions\n");
    closed("S1", "changes A.one", "", "<x>");
    put(
        &dir,
        &feature("open"),
        &file("F901.T01", "changes A.one", "", "", "<x>"),
    );
    promoted(&dir, 1);
    assert!(say("--past-cases-count").contains("does not hold the question yet"));
    put(
        &dir,
        PAGE,
        "## 7. How many past cases would it have caught?\n",
    );
    promoted(&dir, 2);
    assert_eq!(
        say("--past-cases"),
        "UNANSWERED 0 REASKED 0 COUNTED 0, of 0 landed since 2026-12-01T02:00:00Z\n"
    );
    closed("S2", "changes A.one", "", counts);
    closed("S3", "adds A.two: it is so always", "", "<x>");
    closed("S4", "serves A.one", "", "<x>");
    closed(
        "S5",
        "changes A.one",
        "withdrawn: 2026-12-01: a duplicate\n",
        "<x>",
    );
    let inside = file(
        "S6",
        "changes A.one",
        "",
        ", for S7",
        "none on record: `git log`",
    );
    put(
        &dir,
        &format!("{DONE}/S6.md"),
        &inside.replace("rule: changes", "rule: serves"),
    );
    let own = "---\nid: S7\ntitle: a task\ntype: Lane\nrule: changes A.one\n---\n";
    put(&dir, &format!("{DONE}/S7.md"), own);
    put(
        &dir,
        "specs/open/standalone-tasks/S8.md",
        &file("S8", "changes A.one", "", "", "<x>"),
    );
    std::fs::remove_file(dir.join(feature("open"))).unwrap();
    put(
        &dir,
        &feature("closed"),
        &file("F901.T01", "changes A.one", "", "", "<x>"),
    );
    put(
        &dir,
        "specs/closed/features/901-x/tasks/closed/F901.T02.md",
        &file("F901.T02", "changes A.one", "", "", counts),
    );
    let rows = ["S3", "S3", "S2", "901 T02"].map(|t| format!("{{\"task\":\"{t}\"}}\n"));
    put(&dir, &format!(".git/{LOG}"), &rows.concat());
    promoted(&dir, 3);
    let head =
        "UNANSWERED 1 REASKED 25 ± 19.25 COUNTED 2, of 4 landed since 2026-12-01T02:00:00Z\n";
    assert_eq!(say("--past-cases-count"), head);
    let all = say("--past-cases");
    for row in [
        "  S2: caught 4 of 5, stopped 0 of 2; refused for it 1 time(s)\n",
        "  S3: UNANSWERED; refused for it 2 time(s)\n",
        "  S7: none on record; refused for it 0 time(s)\n",
        "  901 T02: caught 4 of 5, stopped 0 of 2; refused for it 1 time(s)\n",
    ] {
        assert!(all.starts_with(head) && all.contains(row), "{all}");
    }
}
