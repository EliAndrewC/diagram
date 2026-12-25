// The taking of main on a scratch repository: a clean merge, a conflict the carry's rules resolve, one they cannot (aborted, filed
// once, `staging` unmoved), a lost swap done again, and the carry's rules and its verified end under a merge.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_lane::lane_log::write;
use serde_json::{json, Value};

use super::super::branches::STAGING;
use super::super::carry::ledger::tests::{BASE, OURS, RESOLVED, THEIRS};
use super::super::carry::{self, Form};
use super::{cli, take, take_main, verified, Sides, Took, MAIN, TAKE_TRIES};
use crate::held::repo;
use l7r_gate_land_base::testkit::TASKS;

// What the taking of main names in a failure: `origin/main` onto `staging`.
const TAKEN: Sides = Sides {
    taken: MAIN,
    onto: "staging",
};

const NOW: &str = "2026-11-28T21:00:00Z";
const TASKS_MD: &str = "specs/451-x/tasks.md";
const REVIEW: &str = "specs/451-x/plan-review.json";
const PLAN: &str = "specs/451-x/plan.md";
const LEDGER: &str = "docs/records/review-ledger/2026-11.md";
const MAIN_REF: &str = "refs/remotes/origin/main";

// The scratch world: the clone (`main` checked out, `origin/main` at its HEAD), and a tool-owned tree detached beside it.
struct World {
    _dir: TempDir,
    root: PathBuf,
    tree: PathBuf,
}

impl World {
    // The clone holding `files` beside the fixture's, `origin/main` and `staging` both at its HEAD.
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        Self::of(repo(tag), files)
    }

    // The clone at `root`, of the real git (`e2e`) or held in memory.
    fn of((dir, root): (TempDir, PathBuf), files: &[(&str, &str)]) -> Self {
        for (rel, text) in files {
            put(&root, rel, text);
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "--allow-empty", "-m", "the world"]);
        git(&root, &["update-ref", MAIN_REF, "HEAD"]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
        let tree = dir.join("tool");
        git(
            &root,
            &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
        );
        Self {
            _dir: dir,
            root,
            tree,
        }
    }

    // A commit of `files` on main, `origin/main` moved to it: its sha.
    fn on_main(&self, files: &[(&str, &str)]) -> String {
        commit(&self.root, files);
        git(&self.root, &["update-ref", MAIN_REF, "HEAD"]);
        self.main()
    }

    // A hand-in's stand-in: a commit of `files` on `staging`'s tip, made in the tool's tree, `staging` moved to it: its sha.
    fn on_staging(&self, files: &[(&str, &str)]) -> String {
        git(&self.tree, &["checkout", "-q", "--detach", STAGING]);
        commit(&self.tree, files);
        git(&self.tree, &["update-ref", STAGING, "HEAD"]);
        self.staging()
    }

    fn main(&self) -> String {
        git(&self.root, &["rev-parse", MAIN_REF])
    }

    fn staging(&self) -> String {
        git(&self.root, &["rev-parse", STAGING])
    }

    fn head(&self) -> String {
        git(&self.tree, &["rev-parse", "HEAD"])
    }

    fn text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.tree.join(rel)).unwrap()
    }

    fn common(&self) -> PathBuf {
        self.root.join(".git")
    }

    // The lane log's lines.
    fn lines(&self) -> Vec<Value> {
        l7r_lane::lane_log::lines_of(&write::path(&self.common()))
    }

    // Another writer's move of `staging`, made with no tree: an empty commit on its tip.
    fn race(&self) -> String {
        let old = self.staging();
        let new = git(
            &self.root,
            &[
                "commit-tree",
                &format!("{old}^{{tree}}"),
                "-p",
                &old,
                "-m",
                "another hand-in",
            ],
        );
        git(&self.root, &["update-ref", STAGING, &new, &old]);
        new
    }
}

// A commit of `files` in `tree`, a file of no text removed. Its subject names the tree, because two sides' commits of one second,
// author and subject would be read as one change and its copy.
fn commit(tree: &Path, files: &[(&str, &str)]) {
    for (rel, text) in files {
        if text.is_empty() {
            std::fs::remove_file(tree.join(rel)).unwrap();
        } else {
            put(tree, rel, text);
        }
    }
    git(tree, &["add", "-A"]);
    let subject = format!("a commit in {}", tree.display());
    git(tree, &["commit", "-qm", &subject]);
}

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

// A plan review record holding one more task's verdict.
fn record(task: Option<&str>) -> String {
    let mut tasks = json!({"T1": {"verdict": "CLEAR", "reviewed": "2026-11-25"}});
    if let Some(t) = task {
        tasks[t] = json!({"verdict": "CLEAR", "reviewed": "2026-11-26"});
    }
    serde_json::to_string_pretty(&json!({"tasks": tasks})).unwrap() + "\n"
}

// The taking that merged `main` into staging where it stands now, resolving `resolved`.
fn merged(w: &World, main: String, resolved: Vec<String>) -> Took {
    Took::Merged {
        main,
        to: w.staging(),
        resolved,
    }
}

#[test]
fn a_clean_merge_is_committed_on_stagings_tip_staging_moved_and_one_line_written() {
    let w = World::new("take-main-clean", &[]);
    // nothing to take while staging holds main
    assert_eq!(take_main(&w.tree, NOW), Ok(Took::Held));
    let old = w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    assert_eq!(take_main(&w.tree, NOW), Ok(Took::Held));
    let main = w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    let took = take_main(&w.tree, NOW);
    let to = w.staging();
    assert_eq!(
        took,
        Ok(Took::Merged {
            main: main.clone(),
            to: to.clone(),
            resolved: Vec::new()
        })
    );
    // a merge commit whose first parent is the tip staging held, its second main's
    assert_eq!(
        git(&w.root, &["rev-list", "--parents", "-n1", &to]),
        format!("{to} {old} {main}")
    );
    // the tree stands detached at staging's tip, clean, holding both sides
    assert_eq!(w.head(), to);
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    assert_eq!(w.text("rust/staged.rs"), "fn staged() {}\n");
    assert_eq!(w.text("rust/filed.rs"), "fn filed() {}\n");
    assert_eq!(
        w.lines(),
        [json!({"utc": NOW, "event": "take-main", "main": main, "to": to})]
    );
    // taken: a second taking finds it held and writes nothing
    let again = cli(&w.tree, NOW);
    assert_eq!(
        (again.code, again.stdout.as_str()),
        (
            0,
            "take-main: staging already holds origin/main - nothing to take\n"
        )
    );
    assert_eq!(w.lines().len(), 1);
    assert_eq!(write::repairs(&w.common()), Vec::<Value>::new());
}

#[test]
fn a_spec_file_conflict_the_carrys_rules_resolve_is_merged_and_named() {
    // each side adds an Occasions line after the same line, the conflict that every parallel carry meets
    let w = World::new("take-main-spec", &[]);
    w.on_staging(&[
        (TASKS_MD, &with_line("T7")),
        ("rust/staged.rs", "fn staged() {}\n"),
    ]);
    let main = w.on_main(&[(TASKS_MD, &with_line("T8"))]);
    let said = cli(&w.tree, NOW);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let to = w.staging();
    assert_eq!(
        said.stdout,
        format!(
            "take-main: origin/main {} merged into staging as {} - verified; resolved {TASKS_MD} (both sides' list lines)\n",
            &main[..10],
            &to[..10]
        )
    );
    let tasks = w.text(TASKS_MD);
    let both = tasks.contains("- none: T7 - tooling only\n- none: T8 - tooling only\n");
    assert!(both, "{tasks}");
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    assert_eq!(w.head(), to);
    assert_eq!(w.lines()[0]["to"], to.as_str());
}

#[test]
fn a_code_conflict_is_aborted_filed_once_as_an_integrate_entry_and_staging_is_not_moved() {
    let w = World::new("take-main-code", &[]);
    let old = w.on_staging(&[
        ("rust/lib.rs", "fn a() { staged() }\n"),
        (TASKS_MD, &with_line("T7")),
    ]);
    let main = w.on_main(&[
        ("rust/lib.rs", "fn a() { filed() }\n"),
        (TASKS_MD, &with_line("T8")),
    ]);
    let files = vec!["rust/lib.rs (a line that is not prose: `fn a() {}`)".to_owned()];
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main: main.clone(),
            files: files.clone(),
            repair: "r1".to_owned()
        })
    );
    // aborted: staging where it stood, the tree at it with nothing in progress and nothing resolved left behind
    assert_eq!(w.staging(), old);
    assert_eq!(w.head(), old);
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    assert_eq!(super::refusals(&w.tree), Ok(Vec::new()));
    assert_eq!(w.text("rust/lib.rs"), "fn a() { staged() }\n");
    // ONE entry, saying why, and the line that names it
    let attempt = format!(
        "git merge of origin/main {} into staging {}, aborted",
        &main[..10],
        &old[..10]
    );
    assert_eq!(
        write::repairs(&w.common()),
        [
            json!({"utc": NOW, "repair": "r1", "feature": "", "tasks": [], "kind": "integrate", "ejected": [],
            "batch": format!("main-{main}"), "why": "main", "units": files, "attempt": attempt})
        ]
    );
    assert_eq!(
        w.lines(),
        [
            json!({"utc": NOW, "event": "take-main", "main": main, "conflict": files, "repair": "r1"})
        ]
    );
    // the next handout meets the same conflict: the same entry, no second line
    let again = cli(&w.tree, "later");
    assert_eq!(again.code, 3);
    assert_eq!(
        again.stderr,
        format!(
            "take-main: origin/main {} NOT taken - the merge stops in rust/lib.rs (a line that is not prose: `fn a() {{}}`) - aborted, staging not moved, repair r1 filed (integrate, why main)\n",
            &main[..10]
        )
    );
    assert_eq!(write::repairs(&w.common()).len(), 1);
    assert_eq!(w.lines().len(), 1);
    assert_eq!(w.staging(), old);
}

#[test]
fn a_lost_swap_is_done_again_on_the_tip_that_stands_and_given_up_after_its_tries() {
    let w = World::new("take-main-lost", &[]);
    w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    let main = w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    // another hand-in moves staging between the merge and its swap, once
    let raced = Cell::new(0);
    let took = take(&w.tree, NOW, &|| {
        if raced.replace(raced.get() + 1) == 0 {
            w.race();
        }
    });
    let to = w.staging();
    assert_eq!(
        took,
        Ok(Took::Merged {
            main: main.clone(),
            to: to.clone(),
            resolved: Vec::new()
        })
    );
    // the merge that moved staging is the second, made on the other writer's tip
    assert_eq!(raced.get(), 2);
    let other = git(&w.root, &["rev-parse", &format!("{to}^1")]);
    assert_eq!(
        git(&w.root, &["rev-list", "--parents", "-n1", &to]),
        format!("{to} {other} {main}")
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &other]),
        "another hand-in"
    );
    assert_eq!(w.lines().len(), 1);
    // a writer that wins every time: given up, staging the other writer's, the tree at it
    let main = w.on_main(&[("rust/more.rs", "fn more() {}\n")]);
    let lost = take(&w.tree, NOW, &|| {
        w.race();
    })
    .unwrap_err();
    let opens = format!(
        "the swap of refs/heads/staging was lost {TAKE_TRIES} times running - main not taken"
    );
    assert!(lost.starts_with(&opens), "{lost}");
    assert_eq!(w.head(), w.staging());
    // staging did not take main
    assert_ne!(git(&w.root, &["merge-base", &main, &w.staging()]), main);
    assert_eq!(w.lines().len(), 1);
}

#[test]
fn a_tree_that_is_not_clean_or_a_missing_ref_is_refused_with_nothing_done() {
    let w = World::new("take-main-refused", &[]);
    let old = w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    put(&w.tree, "rust/staged.rs", "fn edited() {}\n");
    let said = cli(&w.tree, NOW);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.starts_with("take-main: refused - ")
            && said.stderr.contains(
                " is not clean - main is taken only in a clean tool-owned tree: M rust/staged.rs"
            ),
        "{}",
        said.stderr
    );
    assert_eq!(w.staging(), old);
    git(&w.tree, &["checkout", "-q", "--", "."]);
    // no staging: the command that makes it
    git(&w.root, &["update-ref", "-d", STAGING]);
    assert_eq!(
        take_main(&w.tree, NOW),
        Err("refs/heads/staging does not exist - run `make tiers-init`".to_owned())
    );
    git(&w.root, &["update-ref", "-d", MAIN_REF]);
    assert_eq!(
        take_main(&w.tree, NOW),
        Err("origin/main names no commit".to_owned())
    );
    // and outside any repository
    let nowhere = TempDir::new("take-main-nowhere");
    let no = take_main(nowhere.path(), NOW).unwrap_err();
    assert!(no.contains(" is no git tree: "), "{no}");
    assert!(w.lines().is_empty());
}

#[test]
fn the_carrys_verified_end_holds_under_a_merge() {
    // a merge that records main as merged and drops its change (`-s ours`): the carry's `missing` names the dropped file, and the
    // merge's own end says so with the rest of what it asks
    let w = World::new("take-main-end", &[]);
    let old = w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    let main = w.on_main(&[
        ("rust/filed.rs", "fn filed() {}\n"),
        (TASKS_MD, &with_line("T8")),
    ]);
    git(&w.tree, &["merge", "-q", "-s", "ours", "--no-edit", &main]);
    assert_eq!(
        carry::missing(&w.tree, &main, &old, &[], Form::Commit),
        Ok((1, vec!["rust/filed.rs".to_owned()]))
    );
    assert_eq!(
        verified(&w.tree, &main, &old, Some(&Vec::new()), TAKEN),
        Ok(vec![
            "HEAD does not hold origin/main's rust/filed.rs".to_owned()
        ])
    );
    // a merge left uncommitted, asked against another tip: every other thing the end asks
    git(&w.tree, &["checkout", "-q", "--detach", &old]);
    git(&w.tree, &["merge", "-q", "--no-commit", "--no-ff", &main]);
    let every = verified(&w.tree, &main, &main, Some(&Vec::new()), TAKEN).unwrap();
    assert!(every[0].contains("merge"), "{every:?}");
    assert_eq!(
        every[every.len() - 3..],
        [
            "the tree holds staged or changed files after the merge's commit".to_owned(),
            format!(
                "the merge's first parent is not staging's tip {}",
                &main[..10]
            ),
            format!("HEAD does not hold origin/main {}", &main[..10]),
        ]
    );
    git(&w.tree, &["merge", "--abort"]);
    // the true merge holds the file, and its end is verified: the taking moves staging only past it
    assert!(matches!(take_main(&w.tree, NOW), Ok(Took::Merged { .. })));
    assert_eq!(
        carry::missing(&w.tree, &main, &old, &[], Form::Commit),
        Ok((1, Vec::new()))
    );
}

#[test]
fn a_review_record_is_merged_by_its_own_form_keeping_the_entries_main_gained_before_its_tip() {
    // T5 is an entry main gained one commit before its tip. The carry's rule for a pick (`resolve_all`) tells the merged commit's own
    // entries by its parent, which holds T5 already, and would lose it
    let w = World::new(
        "take-main-record",
        &[(REVIEW, &record(None)), (PLAN, "# Plan\n")],
    );
    w.on_staging(&[(REVIEW, &record(Some("T7")))]);
    w.on_main(&[(REVIEW, &record(Some("T5")))]);
    let main = w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    let took = take_main(&w.tree, NOW);
    assert_eq!(
        took,
        Ok(merged(
            &w,
            main,
            vec![format!("{REVIEW} (the record's merge)")]
        ))
    );
    let merged: Value = serde_json::from_str(&w.text(REVIEW)).unwrap();
    let mut held: Vec<&String> = merged["tasks"].as_object().unwrap().keys().collect();
    held.sort();
    assert_eq!(held, ["T1", "T5", "T7"]);
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
}

// Catches a record that each branch added stopping the taking.
#[test]
fn a_review_record_both_branches_added_is_merged_from_an_empty_base() {
    let w = World::new("take-main-record-added", &[(PLAN, "# Plan\n")]);
    w.on_staging(&[(REVIEW, &record(Some("T7")))]);
    let main = w.on_main(&[(REVIEW, &record(Some("T5")))]);
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(merged(
            &w,
            main,
            vec![format!("{REVIEW} (the record's merge)")]
        ))
    );
    let got: Value = serde_json::from_str(&w.text(REVIEW)).unwrap();
    for task in ["T1", "T5", "T7"] {
        assert!(got["tasks"][task].is_object(), "{task}: {got}");
    }
}

// Catches the record beside the standalone tasks stopping the taking, and one merged with no word of the tasks' files: S5's section stands
// as staging's verdict judged it, where main's is of the same day on another text.
#[test]
fn the_standalone_tasks_record_is_merged_beside_their_files() {
    const HOME_REVIEW: &str = "specs/open/standalone-tasks/plan-review.json";
    let section = "### S5 (the wait)\n\nBuilt.\n";
    let file = format!("---\nid: S5\ntitle: a task\nkind: mechanism/tooling\nresearch: rendering\n---\n\n{section}");
    let entry =
        |sha: &str, word: &str| json!({"sha256": sha, "verdict": word, "reviewed": "2026-12-25"});
    let of = |blocks: Value| json!({"blocks": blocks}).to_string() + "\n";
    let w = World::new(
        "take-main-record-home",
        &[
            (HOME_REVIEW, &of(json!({}))),
            ("specs/open/standalone-tasks/S5.md", &file),
        ],
    );
    let held = l7r_base::sha256::hex(section.as_bytes());
    let ours = json!({"### S5 (the wait)": entry(&held, "CLEAR")});
    w.on_staging(&[(HOME_REVIEW, &of(ours))]);
    let theirs = json!({"### S5 (the wait)": entry("other", "BLOCKED"), "### S6 (six)": entry("six", "CLEAR")});
    let main = w.on_main(&[(HOME_REVIEW, &of(theirs))]);
    let resolved = vec![format!("{HOME_REVIEW} (the record's merge)")];
    let took = take_main(&w.tree, NOW);
    assert_eq!(took, Ok(merged(&w, main, resolved)));
    let got: Value = serde_json::from_str(&w.text(HOME_REVIEW)).unwrap();
    let of = |key: &str| got["blocks"][key]["verdict"].clone();
    assert_eq!([of("### S5 (the wait)"), of("### S6 (six)")], ["CLEAR"; 2]);
}

#[test]
fn a_record_no_merge_can_take_stops_the_taking() {
    // one side's record is no JSON
    let w = World::new("take-main-record-odd", &[(REVIEW, &record(None))]);
    let old = w.on_staging(&[(REVIEW, &record(Some("T7")))]);
    let main = w.on_main(&[(REVIEW, "not JSON\n")]);
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files: vec![format!("{REVIEW} (a side is not JSON)")],
            repair: "r1".to_owned()
        })
    );
    assert_eq!((w.staging(), w.head()), (old.clone(), old));
    // one side deleted it, the other changed it
    let w = World::new("take-main-record-gone", &[(REVIEW, &record(None))]);
    w.on_staging(&[(REVIEW, &record(Some("T7")))]);
    let main = w.on_main(&[(REVIEW, "")]);
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files: vec![format!("{REVIEW} (added or deleted by one side)")],
            repair: "r1".to_owned()
        })
    );
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
}

#[test]
fn the_review_ledger_is_merged_by_its_rows_each_kept_once() {
    // git's own union driver would merge this cleanly and leave the ledger holding twice the rows that both sides wrote
    let w = World::new(
        "take-main-ledger",
        &[
            (
                ".gitattributes",
                "docs/records/review-ledger/*.md merge=union\n",
            ),
            (LEDGER, BASE),
        ],
    );
    w.on_staging(&[(LEDGER, OURS)]);
    let main = w.on_main(&[(LEDGER, THEIRS)]);
    let took = take_main(&w.tree, NOW);
    assert_eq!(
        took,
        Ok(merged(
            &w,
            main,
            vec![format!("{LEDGER} (each row kept once)")]
        ))
    );
    assert_eq!(w.text(LEDGER), RESOLVED);
}

#[test]
fn a_clean_merge_through_the_gate_says_it_was_verified_with_nothing_resolved() {
    let w = World::new("take-main-cli-clean", &[]);
    let said = super::cli(&w.tree, &l7r_gate_core::record::repo::utc_now());
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (
            0,
            "take-main: staging already holds origin/main - nothing to take\n"
        )
    );
    w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    let main = w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    let said = cli(&w.tree, NOW);
    let to = w.staging();
    let line = format!(
        "take-main: origin/main {} merged into staging as {} - verified\n",
        &main[..10],
        &to[..10]
    );
    assert_eq!((said.code, said.stdout), (0, line));
}

#[test]
fn a_merge_git_will_not_start_is_filed_as_a_conflict_and_staging_is_not_moved() {
    // main adds a file the tree holds untracked: git refuses the merge with no path unmerged
    let w = World::new("take-main-untracked", &[]);
    let old = w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    let main = w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    put(&w.tree, "rust/filed.rs", "fn mine() {}\n");
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files: vec!["no unmerged path: the merge did not start".to_owned()],
            repair: "r1".to_owned()
        })
    );
    assert_eq!((w.staging(), w.head()), (old.clone(), old));
}

#[test]
fn a_checkout_git_refuses_stops_the_taking_with_its_words() {
    let w = World::new("take-main-locked", &[]);
    let old = w.on_staging(&[("rust/staged.rs", "fn staged() {}\n")]);
    w.on_main(&[("rust/filed.rs", "fn filed() {}\n")]);
    let lock = w.common().join("worktrees/tool/index.lock");
    std::fs::write(&lock, "").unwrap();
    let why = take_main(&w.tree, NOW).unwrap_err();
    let opens = format!("git checkout --detach {} failed in ", &old[..10]);
    let said = why.starts_with(&opens) && why.contains("index.lock");
    assert!(said, "{why}");
    assert_eq!(w.staging(), old);
}

// what only the real git shows: the hooks it runs
mod e2e;

// two sides that added lines at one place, one side's holding the other's
mod held;

// main holding copies of changes that `staging` holds and has built on since
mod copies;

// an ident's list of untested tests changed on both sides
mod untested;
