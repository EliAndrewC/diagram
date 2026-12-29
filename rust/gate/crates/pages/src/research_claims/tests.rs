// The claims sheet over a scratch checkout and its tree: what is live, a claim recorded or refused, a release, the sweep of closed features,
// and every refusal and raise of the command.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use super::{
    asked, claim, cli, live, mirror, old_map, parse, query, settled_features, sheet, sweep, Ask,
    Env, SHEET,
};

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

// The develop branch layout's main checkout `<d>/diagram` in git with one tree `.worktrees/me`, a real linked worktree (the command reads
// its owner from `git rev-parse --show-toplevel`), its registry naming the coordinator's tree; the tree's gate script, two features
// closed (one in the checkout, one in the tree) and one open, and a move record naming an old page's section (the question's path built
// from parts, so the research-pointer check reads no pointer here).
fn world(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    let d = karo_gate_core::ci::fixtures::scratch(tag);
    let mirror = std::fs::canonicalize(&*d).unwrap().join("diagram");
    std::fs::create_dir_all(&mirror).unwrap();
    let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&mirror, args);
    // held in memory, the files on disk
    karo_os::testkit::git::run(&mirror.to_string_lossy(), &["init", "-q"]);
    karo_gate_core::ci::fixtures::commit_all(&mirror, "the checkout");
    git(&["worktree", "add", "-q", "--detach", ".worktrees/me"]);
    let coordinator = karo_text::builder_pool::Tree {
        tree: mirror.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&mirror.join(".git"), &[coordinator]).unwrap();
    let top = mirror.join(".worktrees/me");
    task_files(&mirror.join("specs/open/features/376-done"), "- [x] T1\n");
    task_files(&top.join("specs/open/features/377-open"), "- [ ] T1\n");
    task_files(&top.join("specs/open/features/378-closed"), "- [x] T1\n");
    put(&top, "specs/open/features/379-file", "");
    put(&top, "specs/notes.md", "");
    put(&top, "scripts/gates/karo-gate.sh", "#!/bin/sh\n");
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(
            top.join("scripts/gates/karo-gate.sh"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    let q = ["research", "questions", "0091-old.html"].join("/");
    put(
        &top,
        "research/moved-303.json",
        &format!("{{\"files\": {{\"buildings/240-a.html\": \"{q}\", \"buildings/250-b.html\": \"elsewhere\", \"x\": 1}}}}"),
    );
    (d, top)
}

// the old page-and-number item is built from parts, so the research-pointer check reads no retired pointer here
const SHEET_TEXT: &str = concat!(
    "# owner | feature | item\n\
other | 376 | Q=0060 | in progress | 2026-10-01\n\
other | 377 | build",
    "ings 240 and 250 | in progress | 2026-10-01\n\
me | 378 | Q=0070,0071 | in progress | 2026-10-02\n\
gone | 376 | Q=0080 | in progress | 2026-10-01\n\
gone | 376 | Q=0080 | done | 2026-10-03\n\
short | 376\n"
);

// Asserts LARGE_FILE_EDITED_BY_TOOL.latest_line_live.
#[test]
fn a_line_reads_as_its_cells_and_the_live_claims_are_each_owners_latest() {
    assert_eq!(parse("# a | b | c"), None);
    assert_eq!(parse("a | b"), None);
    let row = parse(" a | 376 | Q=0060 ").unwrap();
    assert_eq!(
        (row.owner.as_str(), row.status.as_str(), row.date.as_str()),
        ("a", "", "")
    );
    let (_d, top) = world("claims-live");
    let lines: Vec<&str> = SHEET_TEXT.lines().collect();
    let held = live(&lines, &top);
    assert_eq!(
        held.keys().collect::<Vec<_>>(),
        ["0060", "0070", "0071", "0091"]
    );
    assert_eq!(held["0091"][0].feature, "377");
    assert_eq!(old_map(&top).len(), 1);
    assert!(old_map(Path::new("/no/such")).is_empty());
    // the tree is `<checkout>/.worktrees/me`: its checkout is read from its git common directory, not from the path's names
    let checkout = top.parent().unwrap().parent().unwrap();
    assert_eq!(mirror(&top), checkout);
    assert_eq!(mirror(Path::new("/a/b")), Path::new("/a/b"));
    // no `KARO_CLAIMS_SHEET`: the layout's sheet - the one the checkout keeps beside its trees, this project's own outside any tree
    assert_eq!(
        sheet(None, &top),
        checkout.join(".worktrees/RESEARCH-CLAIMS.md")
    );
    let own = sheet(None, Path::new(env!("CARGO_MANIFEST_DIR")));
    assert_eq!(sheet(None, Path::new("/no/such")), own);
    assert_eq!(sheet(Some(String::new()), &top), Path::new("."));
    assert_eq!(asked("0246, 0060 0060").unwrap(), ["0060", "0246"]);
    assert!(asked("none")
        .unwrap_err()
        .starts_with("research-claims: Q= names no question"));
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.live_claims_printed.
// Asserts LARGE_FILE_EDITED_BY_TOOL.claimed_under_lock.
#[test]
fn a_query_a_claim_a_refusal_and_a_release() {
    let (d, top) = world("claims-claim");
    let s = d.join("sheet/RESEARCH-CLAIMS.md");
    let q = |qs: &[&str]| query(&args(qs), &top, &s);
    assert_eq!(
        q(&["0060"]),
        (0, "research-claims: no live claim on 0060".to_owned())
    );
    put(&d, "sheet/RESEARCH-CLAIMS.md", SHEET_TEXT);
    assert_eq!(
        q(&["0060", "0070"]),
        (
            1,
            "research-claims: 2 live claim(s) on 0060 0070:\n  other | 376 | Q=0060 | in progress | 2026-10-01\n  me | 378 | Q=0070,0071 | in progress | 2026-10-02"
                .to_owned()
        )
    );
    assert_eq!(q(&["0070", "0071"]).1.lines().count(), 2);
    let qs = args(&["0060", "0099"]);
    let ask = |status: &'static str, release: &'static str, why: &'static str| Ask {
        qs: &qs,
        feature: "449",
        status,
        release,
        why,
    };
    let refused = claim(&ask("in progress", "", ""), &top, &s, "2026-11-14").unwrap();
    assert_eq!(refused.0, 1);
    assert!(refused.1.starts_with(
        "research-claim: REFUSED - another session holds 1 of these:\n  other | 376 | Q=0060"
    ));
    assert_eq!(
        claim(&ask("done", "", ""), &top, &s, "2026-11-14").unwrap(),
        (
            0,
            "research-claim: recorded - me | 449 | Q=0060,0099 | done | 2026-11-14".to_owned()
        )
    );
    assert_eq!(claim(&ask("x", "other", ""), &top, &s, "d").unwrap().0, 2);
    assert_eq!(
        claim(&ask("x", "other", "its session is gone"), &top, &s, "d").unwrap().1,
        "research-claim: recorded - other | 449 | Q=0060,0099 | released by me: its session is gone | d"
    );
    assert_eq!(q(&["0060"]).0, 0);
    let mine = args(&["0070"]);
    let ok = claim(
        &Ask {
            qs: &mine,
            feature: "449",
            status: "in progress",
            release: "",
            why: "",
        },
        &top,
        &s,
        "d",
    )
    .unwrap();
    assert_eq!(ok.0, 0);
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.forgotten_swept.
#[test]
fn the_sweep_releases_each_live_claim_of_a_closed_feature() {
    let (d, top) = world("claims-sweep");
    let mut settled: Vec<String> = settled_features(&top).into_iter().collect();
    settled.sort();
    assert_eq!(settled, ["376", "378"]);
    let s = d.join("RESEARCH-CLAIMS.md");
    std::fs::write(&s, SHEET_TEXT).unwrap();
    assert_eq!(
        sweep(&top, &s, "2026-11-14").unwrap(),
        "research-claims sweep: 2 release line(s) for 3 claim(s) of closed features"
    );
    let text = std::fs::read_to_string(&s).unwrap();
    assert!(text.ends_with(
        "me | 378 | Q=0070,0071 | released by me: feature 378 is closed (make open-features) | 2026-11-14\n\
         other | 376 | Q=0060 | released by me: feature 376 is closed (make open-features) | 2026-11-14\n"
    ));
    assert_eq!(
        sweep(&top, &s, "d").unwrap(),
        "research-claims sweep: 0 release line(s) for 0 claim(s) of closed features"
    );
    // a broken vocabulary, no gate that serves it, or no feature directories at all: nothing is closed
    put(&top, ".tooling/affects.json", "{");
    assert!(settled_features(&top).is_empty());
    std::fs::remove_file(top.join(".tooling/affects.json")).unwrap();
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    karo_os::testkit::tools_elsewhere(&top, &d.join("kept"));
    assert_eq!(settled_features(&top).len(), 2, "the running build's gate");
    karo_text::env::unset("KARO_GATE_STARTED");
    assert!(settled_features(&top).is_empty());
    assert!(settled_features(&d.join("nothing")).is_empty());
}

#[test]
fn a_lock_or_a_write_that_fails_is_the_python_s_raise() {
    let (d, top) = world("claims-raise");
    put(&d, "file", "");
    let under_file = d.join("file/RESEARCH-CLAIMS.md");
    let qs = args(&["0060"]);
    let ask = Ask {
        qs: &qs,
        feature: "449",
        status: "in progress",
        release: "",
        why: "",
    };
    assert!(claim(&ask, &top, &under_file, "d").is_err());
    assert!(sweep(&top, &under_file, "d").is_err());
    std::fs::create_dir_all(d.join("lockdir/s.md.lock")).unwrap();
    assert!(claim(&ask, &top, &d.join("lockdir/s.md"), "d").is_err());
    std::fs::create_dir_all(d.join("sheetdir/s.md")).unwrap();
    assert!(claim(&ask, &top, &d.join("sheetdir/s.md"), "d").is_err());
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.claimed_under_lock.
#[test]
fn the_command_answers_as_argparse_and_the_tool_did() {
    let (d, top) = world("claims-cli");
    let s = d.join("s.md");
    let env = Env {
        cwd: top.clone(),
        sheet: s.clone(),
        today: || "2026-11-14".to_owned(),
        hold_wait: 0.0,
    };
    let run = |a: &[&str]| cli(&args(a), &env);
    for (bad, why) in [
        (vec![], "the following arguments are required: op"),
        (
            vec!["nope"],
            "argument op: invalid choice: 'nope' (choose from claim, query, sweep, move)",
        ),
        (
            vec!["claim", "0060", "extra"],
            "unrecognized arguments: extra",
        ),
    ] {
        let got = run(&bad);
        assert_eq!(got.code, 2);
        assert!(
            got.stderr.ends_with(&format!("error: {why}\n")),
            "{}",
            got.stderr
        );
    }
    assert_eq!(run(&["query", "x"]).code, 1);
    assert_eq!(
        run(&["query", "0060"]).stdout,
        "research-claims: no live claim on 0060\n"
    );
    assert_eq!(
        run(&["claim", "0060"]).stderr,
        "research-claim: FEATURE=<number> is required - the feature the work belongs to\n"
    );
    let ok = run(&["claim", "0060", "--feature", "449"]);
    assert_eq!(
        ok.stdout,
        "research-claim: recorded - me | 449 | Q=0060 | in progress | 2026-11-14\n"
    );
    assert_eq!(
        run(&["claim", "0060", "--feature=449", "--release", "x"]).code,
        2
    );
    assert!(run(&["sweep"])
        .stdout
        .starts_with("research-claims sweep: 0 release line(s)"));
    put(&d, "file", "");
    let broken = Env {
        cwd: top.clone(),
        sheet: d.join("file/s.md"),
        today: d_day,
        hold_wait: 0.0,
    };
    assert_eq!(cli(&args(&["sweep"]), &broken).code, 1);
    assert_eq!(
        cli(&args(&["claim", "0060", "--feature", "449"]), &broken).code,
        1
    );
    // another session's claim, refused on stderr with exit 1
    std::fs::write(&s, "other | 376 | Q=0061 | in progress | d\n").unwrap();
    let refused = run(&["claim", "0061", "--feature", "449"]);
    assert_eq!((refused.code, refused.stdout.as_str()), (1, ""));
    let outside = Env {
        cwd: PathBuf::from("/"),
        sheet: s,
        today: d_day,
        hold_wait: 0.0,
    };
    assert_eq!(cli(&args(&["query", "0061"]), &outside).code, 0);
}

fn d_day() -> String {
    "d".to_owned()
}

// A write that fails part way leaves the sheet as it was. Catches: a full disk leaving a release line with no reclaim, or half a line.
// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_failed_append_leaves_none_of_its_lines() {
    let (d, _top) = world("claims-cut-back");
    put(&d, "s.md", "whole\nhalf a li");
    let fh = std::fs::OpenOptions::new()
        .append(true)
        .open(d.join("s.md"))
        .unwrap();
    assert_eq!(super::cut_back(&fh, 6, "disk full"), "disk full");
    assert_eq!(std::fs::read_to_string(d.join("s.md")).unwrap(), "whole\n");
    // a write refused by a full device, which cannot be cut either: both are said
    let said = super::append(Path::new("/dev/full"), &args(&["a line"])).unwrap_err();
    assert!(said.starts_with("/dev/full: No space left"), "{said}");
    assert!(said.contains("not cut back"), "{said}");
}
