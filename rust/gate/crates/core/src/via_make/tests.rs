// The make check over a process table a test writes.

use std::collections::BTreeMap;
use std::path::Path;

use super::{
    compute, foreign_makefile, lexical, operation, parent_of, refusal, refused, refused_here, Live,
    Procs, OPERATIONS,
};

#[derive(Default)]
struct Tree(BTreeMap<u32, (&'static str, &'static str, Vec<String>)>);

impl Procs for Tree {
    fn ancestry(&self) -> Vec<u32> {
        self.0.keys().copied().collect()
    }

    fn comm(&self, pid: u32) -> String {
        self.0[&pid].0.to_owned()
    }

    fn cwd(&self, pid: u32) -> String {
        self.0[&pid].1.to_owned()
    }

    fn cmdline(&self, pid: u32) -> Vec<String> {
        self.0[&pid].2.clone()
    }
}

fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(|s| (*s).to_owned()).collect()
}

const REPO: &str = "/repo";

#[test]
fn a_python_or_a_gate_between_make_and_this_process_changes_nothing() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let mut t = Tree::default();
    t.0.insert(1, ("karo-gate", "/repo", argv(&["karo-gate"])));
    t.0.insert(2, ("bash", "/repo", argv(&["bash"])));
    t.0.insert(3, ("make", "/repo/sub", argv(&["make", "ci-status"])));
    assert_eq!(compute(&t, Path::new(REPO)), (true, ""));
    assert_eq!(refusal(&t, Path::new(REPO), "op", "t"), None);
}

#[test]
fn no_make_a_make_elsewhere_and_a_foreign_makefile_are_refused() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let mut t = Tree::default();
    t.0.insert(1, ("bash", "/repo", argv(&["bash"])));
    assert_eq!(
        compute(&t, Path::new(REPO)),
        (false, "not invoked through make")
    );
    let text = refusal(&t, Path::new(REPO), "l7r.diagram.ci", "ci-status").unwrap();
    assert!(
        text.contains("REFUSED: l7r.diagram.ci was not run through make")
            && text.contains("make ci-status")
    );
    t.0.insert(2, ("make", "/elsewhere", argv(&["make"])));
    assert!(compute(&t, Path::new(REPO))
        .1
        .contains("does not belong to this repository"));
    t.0.insert(
        3,
        ("gmake", "/repo", argv(&["gmake", "-f", "/tmp/evil.mk"])),
    );
    assert!(!compute(&t, Path::new(REPO)).0);
}

#[test]
fn every_spelling_of_a_makefile_is_judged_where_make_stood() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let repo = Path::new(REPO);
    let foreign = |words: &[&str]| foreign_makefile(&argv(words), "/repo", repo);
    assert!(
        foreign(&["make", "-f", "/tmp/x"])
            && foreign(&["make", "--file=/tmp/x"])
            && foreign(&["make", "-f/tmp/x"])
            && foreign(&["make", "--makefile", "../../tmp/x"])
    );
    assert!(
        !foreign(&["make", "-f", "Makefile"])
            && !foreign(&["make"])
            && !foreign(&["make", "-f"])
            && !foreign(&["make", "--file=sub/Makefile"])
    );
    assert_eq!(lexical(Path::new("/a/./b/../c")), Path::new("/a/c"));
    assert_eq!(lexical(Path::new("./a")), Path::new("a"));
}

#[test]
fn the_live_process_table_reads_this_process() {
    let live = Live;
    let chain = live.ancestry();
    assert_eq!(chain[0], std::process::id());
    assert!(
        !live.comm(chain[0]).is_empty()
            && !live.cwd(chain[0]).is_empty()
            && !live.cmdline(chain[0]).is_empty()
    );
    assert_eq!(live.comm(u32::MAX), "");
    assert_eq!(live.cwd(u32::MAX), "");
    assert_eq!(parent_of("12 (a) b) S 34 x"), Some(34));
    assert_eq!(parent_of("garbage"), None);
}

// Every operation is refused with no make above it, its target named, and runs under this project's make.
#[test]
fn each_operation_runs_under_make_alone() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let repo = Path::new(REPO);
    let mut bare = Tree::default();
    bare.0.insert(1, ("bash", "/repo", argv(&["bash"])));
    let mut made = Tree::default();
    made.0.insert(1, ("make", "/repo", argv(&["make", "x"])));
    for (words, target) in OPERATIONS.iter().copied() {
        let mut args: Vec<String> = words.split(' ').map(str::to_owned).collect();
        args.push("498".to_owned());
        let said = refused(&args, &bare, repo).unwrap();
        assert_eq!((said.code, said.stdout.as_str()), (2, ""), "{words}");
        let named = said.stderr.contains(&format!("make {target}\x1b"));
        assert!(named, "{words}");
        assert_eq!(refused(&args, &made, repo), None, "{words}");
    }
}

// What stands close to an operation and is none: a question of the same verb, a check, a filing the lane's runner makes with no make
// above it, a longer word, no word at all.
#[test]
fn a_question_and_a_command_started_without_make_pass() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    for line in [
        "tick --land-check 498 n T01",
        "tick --resolve 498",
        "check spec-lint",
        "task-add --form file",
        "gm-review list",
        "gm-review",
        "rust base",
        "impl-check 498",
        "rust hamlet",
        "lane segment",
        "lane tiers",
        "lane review state 461-1",
        "claims --root . gate",
        "claims --root . coverage --rust",
        "record record-owed --root . --ruled-since 1",
        "record archive unheld --since x",
        "record modal-triage --root . bundle",
        "record site --check",
        "record money-conversions --check",
        "reviews prereq named --clone .",
        "builder-tree pushed",
        "paperwork-tree list",
        "",
    ] {
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        assert_eq!(operation(&args), None, "{line}");
        assert_eq!(refused(&args, &Tree::default(), Path::new(REPO)), None);
        let unasked = || panic!("the repository is asked for an operation alone");
        assert_eq!(refused_here(&args, unasked), None);
    }
}

// The flag that has a question write, wherever it stands.
#[test]
fn a_flag_that_writes_is_found_among_the_words() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let row = operation(&argv(&["impl-check", "498", "--file"])).unwrap();
    assert_eq!(row.1, "impl-check");
}

// Would catch: a recipe's `--root <dir>` before the form hiding the operation from the list.
#[test]
fn the_repository_named_before_the_form_hides_nothing() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    for (line, target) in [
        ("claims --root . carry --feature 498", "claims-carry"),
        ("claims --ro . rekey", "claims-rekey"),
        ("claims --root=. record --bundle b", "claims-checked"),
        ("claims --delta-base=x triaged", "claims-triaged"),
        ("record modal-triage --root . record", "modal-triaged"),
        (
            "record record-owed --root . --answer quote-check",
            "record-checked",
        ),
    ] {
        let args: Vec<String> = line.split(' ').map(str::to_owned).collect();
        assert_eq!(operation(&args).map(|o| o.1), Some(target), "{line}");
    }
    assert_eq!(operation(&argv(&["claims", "--root"])), None);
}

// This process's own table, against a repository no make can stand in.
#[test]
fn an_operation_of_this_process_is_judged_by_its_own_table() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let args = argv(&["set-down", "498"]);
    let nowhere = Path::new("/no/such/repo");
    let said = refused(&args, &Live, nowhere).unwrap();
    assert!(said.stderr.contains("make set-down"));
    // the launcher's tree where this run has one, else the repository named
    let tree = crate::codeid::gate_tree(nowhere);
    assert_eq!(
        refused_here(&args, || nowhere.into()),
        refused(&args, &Live, &tree)
    );
}

// Each operation's target stands in the make files, and its recipes run the operation's verb.
#[test]
fn each_operation_names_a_target_that_stands() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/make");
    let text: String = std::fs::read_dir(dir)
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    // a project's own programs answer these, and its repository holds their recipes
    let elsewhere = karo_project::testkit::elsewhere("verbs");
    for (words, target) in OPERATIONS.iter().copied() {
        let verb = words.split(' ').next().unwrap();
        let its = elsewhere.iter().any(|v| v == verb);
        if its && !text.contains(&format!("\n{target}:")) {
            continue;
        }
        assert!(text.contains(&format!("\n{target}:")), "{target}");
        let run = ["karo-gate.sh\" ", "karo-gate.sh "].iter().any(|g| {
            [" ", "\n"]
                .iter()
                .any(|end| text.contains(&format!("{g}{verb}{end}")))
        });
        assert!(run || its, "{verb}");
    }
}
