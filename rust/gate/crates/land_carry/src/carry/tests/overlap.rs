// Each carry writes one `overlap` line to the event log, with its commit, parent and base, how it went, and its conflicted files by
// class: for a clean pick, a resolved one, a stopped one and the no-commit apply. [`class`] names each class.

use std::path::Path;

use serde_json::{json, Value};

use super::super::apply::{apply, Applied};
use super::super::overlap::{by_class, class};
use super::{carried, commit, git, trees, with_line, TASKS_MD};

// Every `overlap` line in the tree's event logs, in order.
fn lines(root: &Path) -> Vec<Value> {
    let dir = root.join(".git/karo-events");
    let mut logs: Vec<_> = std::fs::read_dir(&dir)
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    logs.sort();
    logs.iter()
        .flat_map(|p| {
            std::fs::read_to_string(p)
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .filter(|v| v["src"] == "overlap")
        .collect()
}

#[test]
fn each_class_is_named() {
    karo_project::testkit::shop();
    for (path, want) in [
        ("specs/open/features/468-x/tasks.md", "spec"),
        ("specs/open/features/468-x/noted.jsonl", "spec"),
        ("docs/generated/make-targets.html", "generated"),
        ("docs/generated/claims-index.json", "generated"),
        (".tooling/logs/review-ledger/2026-11.md", "record-log"),
        ("research/not-kept.jsonl", "record-log"),
        ("Makefile", "registry"),
        ("scripts/make/lane.mk", "registry"),
        ("docs/process/HISTORY_NEVER_REWRITTEN/why.md", "registry"),
        (
            "docs/process/HISTORY_NEVER_REWRITTEN/ident.json",
            "registry",
        ),
        ("docs/process/reviewer-notes.md", "other"),
        ("docs/process/coverage.jsonl", "record-log"),
        ("docs/process/X/log.jsonl", "record-log"),
        ("docs/process/guards/CLAUDE.md", "registry"),
        ("rust/guard/guide/03-guards.md", "registry"),
        ("rust/gate/CLAUDE.md", "registry"),
        ("rust/gate/crates/land/Cargo.toml", "registry"),
        ("docs/process/audits/x.md", "registry"),
        ("docs/process/process-decisions.md", "registry"),
        ("docs/process/process-decisions/part-3.md", "registry"),
        ("rust/gate/crates/land_run/src/lib.rs", "code"),
        ("scripts/sync-with-main.sh", "code"),
        ("tests/hooks/x.txt", "code"),
        ("docs/guidance/maps/usage.md", "other"),
        ("pool/hamlet/notes.md", "other"),
    ] {
        assert_eq!(class(path), want, "{path}");
    }
    // the project's own guards are listed as the tools' are
    let own = karo_project::here().folder("guards").unwrap();
    let of = |rest: &str| class(&format!("{own}/src/{rest}"));
    assert_eq!(
        ["guards.rs", "lib.rs", "guards/a.rs"].map(of),
        ["registry", "registry", "code"]
    );
    let paths = ["rust/a.rs", "Makefile", "rust/b.rs"].map(str::to_owned);
    assert_eq!(
        Value::Object(by_class(&paths)),
        json!({"code": ["rust/a.rs", "rust/b.rs"], "registry": ["Makefile"]})
    );
}

#[test]
fn a_clean_carry_writes_its_line_with_no_conflict() {
    // a clean carry writes its line too
    let (_dir, root, builder) = trees("overlap-clean");
    commit(&builder, "T42: code", &[("rust/held.rs", "fn held() {}\n")]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let parent = git(&builder, &["rev-parse", "HEAD^"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(carried(&root, &builder).0, 0);
    let got = lines(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    let l = &got[0];
    assert_eq!(
        (&l["ev"], &l["step"], &l["form"], &l["outcome"], &l["code"]),
        (
            &json!("Phase"),
            &json!("carry"),
            &json!("commit"),
            &json!("clean"),
            &json!(0)
        )
    );
    assert_eq!(
        (
            l["commit"].as_str(),
            l["parent"].as_str(),
            l["base"].as_str()
        ),
        (
            Some(sha.as_str()),
            Some(parent.as_str()),
            Some(base.as_str())
        )
    );
    assert_eq!((&l["conflicted"], &l["conflicts"]), (&json!(0), &json!({})));
}

#[test]
fn a_resolved_carry_names_its_conflicts_by_class_and_its_done_ref_s_task() {
    let (_dir, root, builder) = trees("overlap-resolved");
    commit(
        &builder,
        "T269: code",
        &[
            ("rust/detect.rs", "fn detect() {}\n"),
            (TASKS_MD, &with_line("T269")),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    // the commit is kept on its handout's task branch: the branch's first task is named, as a done ref's is
    git(
        &root,
        &["update-ref", "refs/heads/task/451-T269+T271", &sha],
    );
    commit(
        &root,
        "T270 landed here first",
        &[(TASKS_MD, &with_line("T270"))],
    );
    assert_eq!(carried(&root, &builder).0, 0);
    let got = lines(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    let l = &got[0];
    assert_eq!(
        (&l["outcome"], &l["code"], &l["conflicted"]),
        (&json!("resolved"), &json!(0), &json!(1))
    );
    assert_eq!(l["conflicts"], json!({"spec": [TASKS_MD]}));
    assert_eq!(l["task"], "T269");
}

#[test]
fn a_stopped_carry_and_a_stopped_apply_name_the_code_they_stopped_on() {
    let (_dir, root, builder) = trees("overlap-stopped");
    commit(
        &builder,
        "T269: code",
        &[("rust/lib.rs", "fn builder() {}\n")],
    );
    commit(
        &root,
        "the clone's own edit",
        &[("rust/lib.rs", "fn clone() {}\n")],
    );
    assert_eq!(carried(&root, &builder).0, 2);
    let got = lines(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(
        (&got[0]["outcome"], &got[0]["code"]),
        (&json!("stopped"), &json!(2))
    );
    assert_eq!(got[0]["conflicts"], json!({"code": ["rust/lib.rs"]}));
    // the no-commit form, which a hand-in applies by, writes the same line with `form` no-commit
    git(&root, &["cherry-pick", "--abort"]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(_))
    ));
    let got = lines(&root);
    assert_eq!(got.len(), 2, "{got:?}");
    assert_eq!(
        (&got[1]["form"], &got[1]["outcome"]),
        (&json!("no-commit"), &json!("stopped"))
    );
    assert_eq!(got[1]["conflicts"], json!({"code": ["rust/lib.rs"]}));
}

#[test]
fn a_clean_apply_writes_its_line() {
    let (_dir, root, builder) = trees("overlap-apply");
    commit(&builder, "T42: code", &[("rust/held.rs", "fn held() {}\n")]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Verified { .. })
    ));
    let got = lines(&root);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(
        (&got[0]["form"], &got[0]["outcome"], &got[0]["code"]),
        (&json!("no-commit"), &json!("clean"), &json!(0))
    );
}

// Catches a landing held by other tasks' edits that writes no `held` line, or one where nothing holds it.
#[test]
fn a_held_landing_writes_one_held_line_naming_each_file() {
    let (_dir, root) = crate::held::repo("overlap-held");
    let rooted = karo_text::env::Rooted::with(&root, &[]);
    let tasks = ["T1".to_owned()];
    super::super::overlap::held(&rooted, ("451", &tasks), &std::collections::BTreeMap::new());
    assert!(lines(&root).is_empty());
    let held = std::collections::BTreeMap::from([(
        "src/t2.rs".to_owned(),
        ("T2".to_owned(), "2099-01-01T00:00:00Z".to_owned()),
    )]);
    super::super::overlap::held(&rooted, ("451", &tasks), &held);
    let said = lines(&root);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        (&said[0]["step"], &said[0]["task"]),
        (&json!("held"), &json!("T1"))
    );
    assert_eq!(
        said[0]["held"]["src/t2.rs"],
        json!({"task": "T2", "at": "2099-01-01T00:00:00Z"})
    );
}
