// The conflict told before a builder compiles: what refuses, what a rule resolves and so does not, whose tree is asked, and that a git
// that fails stops nothing.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_gate_land_base::testkit::with_line;
use l7r_text::builder_pool::{self, Base};

use super::super::super::tests::has;
use super::super::super::unfinished::unstartable;
use super::super::tests::{commit, handed_out, holds, landed, pool, SCRATCH};
use super::super::Named;
use super::{cli, cli_at, Steps, CONFLICT};

const STAGING: &str = "refs/heads/staging";
const CODE: &str = "rust/lib.rs";
const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
const PLAN: &str = "specs/open/features/451-x/plan.md";
const PAGE: &str = "docs/generated/make-targets.html";
const REFS: &str = "docs/process/FLOW_RULE/refs.json";

fn ask(tree: &Path, form: &str) -> Reply {
    cli_at(
        &[form.to_owned()],
        tree,
        &|_| Ok(Base::Staged),
        &Steps::default(),
    )
}

// `staging` moved to a commit of `files` in the checkout.
fn on_staging(root: &Path, subject: &str, files: &[(&str, &str)]) {
    commit(root, subject, files);
    git(root, &["update-ref", STAGING, "HEAD"]);
}

fn silent(said: &Reply) {
    let got = (said.code, said.stdout.as_str(), said.stderr.as_str());
    assert_eq!(got, (0, "", ""));
}

// Asserts CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.resolution_tested.
#[test]
fn a_conflict_in_code_refuses_and_the_named_route_ends_in_a_pass() {
    let (_dir, root, tree) = pool("foreseen-code");
    on_staging(&root, "500 T70: theirs", &[(CODE, "fn theirs() {}\n")]);
    put(&tree, CODE, "fn mine() {}\n");
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    // the rule read the base's line, which a scratch index with no stages never gives
    has(
        &said.stderr,
        &format!("  {CODE} (both sides changed the passage at `fn a() {{}}`)\n"),
    );
    has(
        &said.stderr,
        "Run: make builder-done T=T01 F=9001 ONTO_STAGING=1\n",
    );
    // any compile is one the resolution owes again, so `make rust-test` is refused as well
    let compile = ask(&tree, "compile");
    assert_eq!((compile.code, &compile.stderr), (CONFLICT, &said.stderr));
    // the command it names: the conflict left in the tree, resolved, added, and the question asked again
    let args = ["T01".to_owned(), "9001".to_owned()];
    let bring = || super::super::onto_staging::run(&args, &tree, Named::default());
    assert_eq!(bring().code, 2);
    put(&tree, CODE, "fn theirs() {}\nfn mine() {}\n");
    git(&tree, &["add", "--", CODE]);
    silent(&ask(&tree, "refuse"));
    // staging moves again before the hand-in: told again, and the route is still open
    on_staging(&root, "500 T71: again", &[(CODE, "fn others() {}\n")]);
    assert_eq!(ask(&tree, "refuse").code, CONFLICT);
    // but the resolution in hand can still be tested: one line, and the compile goes on
    let told = ask(&tree, "compile");
    assert_eq!((told.code, told.stderr.lines().count()), (0, 1));
    has(&told.stderr, " in rust/lib.rs;");
    let said = bring();
    has(
        &said.stderr,
        "with a conflict no rule resolves: rust/lib.rs",
    );
    put(&tree, CODE, "fn others() {}\nfn mine() {}\n");
    git(&tree, &["add", "--", CODE]);
    silent(&ask(&tree, "refuse"));
    assert_eq!(bring().code, 0);
    assert!(!holds(&root, SCRATCH));
    silent(&ask(&tree, "refuse"));
}

// Would catch a check that refuses what the hand-in takes: both sides' lines at one place of a tasks.md, sections at one place of a plan.md,
// the generated page and an ident's list, which the apply writes again. Each is git's conflict alone, and the hand-in is asked too.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn what_a_rule_resolves_is_no_conflict() {
    let (_dir, root, tree) = pool("foreseen-rule");
    let plan = |t: &str| format!("# Plan\n\n### {t} (its section)\n\nWhat {t} does.\n");
    let refs = |by: &str| format!("{{\"names\": [\"{by}\"]}}\n");
    on_staging(
        &root,
        "the base",
        &[
            (PAGE, "base\n"),
            (PLAN, "# Plan\n"),
            ("docs/process/FLOW_RULE/CLAUDE.md", "the summary\n"),
            ("docs/process/FLOW_RULE/why.md", "Why.\n"),
            (REFS, &refs("base")),
        ],
    );
    handed_out(&root, &tree);
    let sides = |t: &str| {
        [
            (TASKS_MD, with_line(t)),
            (PLAN, plan(t)),
            (PAGE, format!("{t}\n")),
            (REFS, refs(t)),
        ]
    };
    let theirs = sides("T270");
    on_staging(
        &root,
        "theirs",
        &theirs.each_ref().map(|(p, text)| (*p, text.as_str())),
    );
    for (path, text) in sides("T271") {
        put(&tree, path, &text);
        silent(&ask(&tree, "refuse"));
        git(&tree, &["add", "-A"]);
        let staged = git(&tree, &["write-tree"]);
        let work = git(
            &tree,
            &["commit-tree", &staged, "-p", "HEAD", "-m", "the work"],
        );
        let merge = [
            "merge-tree",
            "--write-tree",
            "--merge-base=HEAD",
            STAGING,
            &work,
        ];
        let (rc, _) = super::super::git(&tree, &merge).unwrap();
        assert_eq!(
            rc, 1,
            "git merges {path} by itself, so nothing was asked of its rule"
        );
        git(&tree, &["reset", "-q", "--hard"]);
    }
    for (path, text) in &sides("T271")[..2] {
        put(&tree, path, text);
    }
    silent(&ask(&tree, "refuse"));
    landed(&hand_in(&tree));
}

// Would catch a conflict in documents that sends a tree onto `staging` before its compile, and one in code that hides behind them.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.documents_told.
#[test]
fn a_conflict_in_documents_alone_is_one_line_and_the_checks_go_on() {
    let (_dir, root, tree) = pool("foreseen-documents");
    let names: Vec<String> = (0..7)
        .map(|n| format!("docs/process/X/{n}.jsonl"))
        .collect();
    let on = |from: &str, text: &str, files: &[String]| {
        let files: Vec<(&str, &str)> = files.iter().map(|p| (p.as_str(), text)).collect();
        on_staging(&root, from, &files);
    };
    on("theirs", "{\"a\": 1}\n", &names[..1]);
    put(&tree, &names[0], "{\"b\": 2}\n");
    for form in ["refuse", "compile"] {
        let told = ask(&tree, form);
        assert_eq!((told.code, told.stderr.lines().count()), (0, 1));
        has(
            &told.stderr,
            " in documents alone: docs/process/X/0.jsonl; ",
        );
    }
    // the hand-in stops on it all the same
    let said = hand_in(&tree);
    has(
        &said.stderr,
        "with a conflict no rule resolves: docs/process/X/0.jsonl",
    );
    // past the few named, the rest are counted
    let (_dir, root, tree) = pool("foreseen-documents-many");
    let files: Vec<(&str, &str)> = names.iter().map(|p| (p.as_str(), "{\"a\": 1}\n")).collect();
    on_staging(&root, "theirs", &files);
    names.iter().for_each(|p| put(&tree, p, "{\"b\": 2}\n"));
    has(&ask(&tree, "refuse").stderr, "4.jsonl and 2 more; ");
    // a file of code beside them refuses as ever, and a setting is code
    for code in [CODE, "docs/settings/x.json"] {
        on_staging(&root, "code too", &[(code, "{\"theirs\": 1}\n")]);
        put(&tree, code, "{\"mine\": 1}\n");
        assert_eq!(ask(&tree, "refuse").code, CONFLICT);
        std::fs::remove_file(tree.join(code)).unwrap();
        git(&tree, &["checkout", "-q", "HEAD", "--", CODE]);
    }
}

// `make builder-done T=T01 F=9001` in the tree.
fn hand_in(tree: &Path) -> Reply {
    super::super::tests::handed(tree, "staged", &super::super::none)
}

// Two edits of one box are a choice no rule makes, so the rules are asked and not passed over.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_tasks_file_its_rule_cannot_settle_is_told_and_a_deleted_file_refuses() {
    let (_dir, root, tree) = pool("foreseen-choice");
    let edited = |to: &str| l7r_gate_land_base::testkit::TASKS.replace("T9 nine", to);
    let theirs = edited("T9 theirs");
    on_staging(
        &root,
        "theirs",
        &[(TASKS_MD, &theirs), (CODE, "fn theirs() {}\n")],
    );
    put(&tree, TASKS_MD, &edited("T9 mine"));
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, 0);
    has(&said.stderr, &format!(" in documents alone: {TASKS_MD}; "));
    assert!(!said.stderr.contains("added or deleted"), "{}", said.stderr);
    // a file deleted in the tree and changed on staging
    git(&tree, &["checkout", "--", TASKS_MD]);
    std::fs::remove_file(tree.join(CODE)).unwrap();
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    has(&said.stderr, &format!("  {CODE} ("));
}

// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn an_uncommitted_new_file_counts_and_the_tree_is_left_as_it_was() {
    let (_dir, root, tree) = pool("foreseen-new");
    let at = git(&tree, &["rev-parse", "--absolute-git-dir"]);
    let index = || std::fs::read(Path::new(&at).join("index")).unwrap();
    on_staging(&root, "theirs", &[("rust/new.rs", "fn theirs() {}\n")]);
    let before = index();
    silent(&ask(&tree, "refuse"));
    assert_eq!(index(), before);
    put(&tree, "rust/new.rs", "fn mine() {}\n");
    let refs = git(&root, &["for-each-ref"]);
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    has(&said.stderr, "rust/new.rs");
    assert_eq!(index(), before);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/new.rs");
    assert_eq!(git(&root, &["for-each-ref"]), refs);
    let trees = git(&root, &["worktree", "list"]);
    assert_eq!(trees.lines().count(), 2, "{trees}");
}

// An ask past its time is ended by its script, which says from this file what the time went to.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.silence_refused.
#[test]
fn each_step_is_written_as_it_begins() {
    let (dir, root, tree) = pool("foreseen-steps");
    on_staging(&root, "theirs", &[(CODE, "fn theirs() {}\n")]);
    put(&tree, CODE, "fn mine() {}\n");
    let at = dir.join("steps");
    std::fs::write(&at, "").unwrap();
    let steps = Steps(Some(at.clone()));
    let words = ["compile".to_owned()];
    let said = cli_at(&words, &tree, &|_| Ok(Base::Staged), &steps);
    assert_eq!(said.code, CONFLICT);
    let text = std::fs::read_to_string(&at).unwrap();
    let rows: Vec<(f64, &str)> = text
        .lines()
        .map(|l| l.split_once(' ').unwrap())
        .map(|(at, step)| (at.parse().unwrap(), step))
        .collect();
    assert!(rows.is_sorted_by_key(|r| r.0), "{text}");
    let named: Vec<&str> = rows.iter().map(|r| r.1).collect();
    assert_eq!(
        named,
        [
            "the tree's hold and base",
            "what the work and staging each changed",
            "the work written as a commit",
            "the merge and the rules of its conflicts",
            "the pool's log and the tasks' refs",
        ]
    );
}

// A file of git's union merge that both edited stops no hand-in, so the ask ends without reading it; a conflict beside it is told, and it
// is named in none. One of 19 MB took the ask past its limit.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_file_of_the_union_merge_that_both_edited_is_never_read() {
    let (dir, root, tree) = pool("foreseen-union");
    let rules = (".gitattributes", "log.jsonl merge=union\n");
    on_staging(&root, "the base", &[rules, ("log.jsonl", "0\n")]);
    handed_out(&root, &tree);
    let theirs = [("log.jsonl", "0\n1\n"), (CODE, "fn theirs() {}\n")];
    on_staging(&root, "theirs", &theirs);
    put(&tree, "log.jsonl", "0\n2\n");
    let at = dir.join("steps");
    std::fs::write(&at, "").unwrap();
    let steps = Steps(Some(at.clone()));
    let words = ["refuse".to_owned()];
    silent(&cli_at(&words, &tree, &|_| Ok(Base::Staged), &steps));
    let text = std::fs::read_to_string(&at).unwrap();
    let last = "what the work and staging each changed\n";
    assert!(text.ends_with(last), "{text}");
    put(&tree, CODE, "fn mine() {}\n");
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    has(&said.stderr, CODE);
    assert!(!said.stderr.contains("log.jsonl"), "{}", said.stderr);
}

// Only what both sides changed is read: a file the work moved is found under its new name, and one left unmerged beside the question
// hides no conflict.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_moved_file_is_followed_and_an_unmerged_one_beside_it_hides_nothing() {
    let (_dir, root, tree) = pool("foreseen-moved");
    let text = |last: &str| format!("fn a() {{}}\nfn b() {{}}\nfn c() {{}}\nfn d() {{}}\n{last}");
    on_staging(&root, "the base", &[("rust/old.rs", &text(""))]);
    handed_out(&root, &tree);
    on_staging(&root, "theirs", &[("rust/old.rs", &text("fn e() {}\n"))]);
    std::fs::rename(tree.join("rust/old.rs"), tree.join("rust/moved.rs")).unwrap();
    silent(&ask(&tree, "refuse"));
    std::fs::rename(tree.join("rust/moved.rs"), tree.join("rust/old.rs")).unwrap();
    put(&tree, "rust/old.rs", &text("fn mine() {}\n"));
    let blob = git(&tree, &["rev-parse", &format!("HEAD:{CODE}")]);
    let stage = |n: u8| format!("100644 {blob} {n}\t{CODE}\n");
    let mut set = std::process::Command::new("git");
    set.arg("-C")
        .arg(&tree)
        .args(["update-index", "--index-info"]);
    let gone = format!("0 {}\t{CODE}\n", "0".repeat(blob.len()));
    let rows = gone + &stage(1) + &stage(2) + &stage(3);
    let done = l7r_os::spawn::fed_bytes(&mut set, rows.into_bytes()).unwrap();
    assert!(done.status.success());
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    has(&said.stderr, "  rust/old.rs (");
    assert!(!said.stderr.contains(CODE), "{}", said.stderr);
}

// Would catch an ask that writes again every file the work edited (S1924), and one that loses the other end of a moved file: a whole
// directory of new files, one staged, and more files than are named to one command.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn of_a_large_move_only_what_may_conflict_is_written_and_the_moved_file_is_followed() {
    let (_dir, root, tree) = pool("foreseen-large-move");
    let text = |n: usize| {
        (0..20)
            .map(|l| format!("fn f{n}_{l}() {{}}\n"))
            .collect::<String>()
    };
    let files: Vec<(String, String)> = (0..220)
        .map(|n| (format!("old/f{n}.rs"), text(n)))
        .collect();
    let mut base: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&**p, &**t)).collect();
    base.push(("edited.rs", "fn e() {}\n"));
    on_staging(&root, "500 T70: base", &base);
    handed_out(&root, &tree);
    let from = git(&root, &["rev-parse", STAGING]);
    for (n, (path, text)) in files.iter().enumerate() {
        std::fs::remove_file(tree.join(path)).unwrap();
        put(&tree, &format!("new/f{n}.rs"), &format!("{text}// moved\n"));
    }
    put(&tree, "edited.rs", "fn e2() {}\n");
    git(&tree, &["add", "--", "old/f3.rs", "new/f3.rs"]);
    let theirs = text(3).replace("f3_0", "g");
    on_staging(
        &root,
        "500 T71: apart from the move",
        &[("old/f3.rs", &theirs)],
    );
    let paths = || {
        let tip = git(&root, &["rev-parse", STAGING]);
        let changed = super::both_changed(&tree, &from, &tip).unwrap().unwrap();
        super::written(&tree, changed).unwrap()
    };
    let named = paths();
    assert_eq!(named.len(), 440);
    assert!(!named.contains(&"edited.rs".to_owned()));
    // it is apart from the move's own line, and git joins the two at the new place
    silent(&ask(&tree, "refuse"));
    // one beside that line conflicts there
    let theirs = format!("{}fn theirs() {{}}\n", text(3));
    on_staging(&root, "500 T72: on it", &[("old/f3.rs", &theirs)]);
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    has(&said.stderr, "  new/f3.rs (");
}

// A commit made in the tree by hand is the hand-in's too, so its conflict is told; past a few files the rest are counted.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn a_commit_since_the_handout_counts_and_many_files_are_counted() {
    let (_dir, root, tree) = pool("foreseen-since");
    let start = builder_pool::Started {
        start: "develop".to_owned(),
        base: git(&tree, &["rev-parse", "HEAD"]),
    };
    builder_pool::set_started(&root.join(".git"), &tree, &start).unwrap();
    let names: Vec<String> = (0..7).map(|n| format!("rust/n{n}.rs")).collect();
    let all = |text: &'static str| -> Vec<(&str, &str)> {
        names.iter().map(|n| (n.as_str(), text)).collect()
    };
    on_staging(&root, "theirs", &all("fn theirs() {}\n"));
    commit(&tree, "carried by hand", &all("fn mine() {}\n"));
    let said = ask(&tree, "refuse");
    assert_eq!(said.code, CONFLICT);
    has(&said.stderr, "  and 2 more\n");
}

// Asserts CONFLICT_ASKED_BEFORE_COMPILE.unaskable_goes_on.
#[test]
fn a_git_that_fails_or_a_staging_that_is_not_there_is_one_line_and_goes_on() {
    let (_dir, root, tree) = pool("foreseen-open");
    let open = |said: &Reply, why: &str| {
        assert_eq!((said.code, said.stderr.lines().count()), (0, 1));
        has(&said.stderr, "meets-staging: not asked ");
        has(&said.stderr, why);
    };
    open(&ask(&tree, "refuse"), "does not exist");
    on_staging(&root, "theirs", &[(CODE, "fn theirs() {}\n")]);
    put(&tree, CODE, "fn mine() {}\n");
    for sub in ["merge-base", "diff", "commit-tree", "-c", "ls-tree"] {
        open(&unstartable(sub, || ask(&tree, "refuse")), "git: ");
    }
    // the base read as no commit's
    let gone = super::foresee::stops(&tree, "HEAD", "0000000");
    has(&gone.unwrap_err(), "git merge-tree said: ");
}

// Asserts CONFLICT_ASKED_BEFORE_COMPILE.handed_in_trees_asked.
#[test]
fn a_tree_no_builder_hands_in_from_is_not_asked() {
    let (_dir, root, tree) = pool("foreseen-whose");
    on_staging(&root, "theirs", &[(CODE, "fn theirs() {}\n")]);
    put(&tree, CODE, "fn mine() {}\n");
    // the coordinator's own checkout, held by no task
    silent(&ask(&root, "refuse"));
    // a hand-in that goes elsewhere
    let words = ["refuse".to_owned()];
    silent(&cli_at(
        &words,
        &tree,
        &|_| Ok(Base::Origin),
        &Steps::default(),
    ));
    silent(&cli(&words, &tree));
    // released, or reserved for the lane
    for tasks in [vec![], vec![builder_pool::LANE.to_owned()]] {
        let mut trees = builder_pool::read_all(&root.join(".git"));
        for t in trees.iter_mut().filter(|t| t.tree == tree) {
            t.tasks.clone_from(&tasks);
        }
        builder_pool::write(&root.join(".git"), &trees).unwrap();
        silent(&ask(&tree, "refuse"));
    }
    assert_eq!(cli(&[], &tree).code, 2);
}
