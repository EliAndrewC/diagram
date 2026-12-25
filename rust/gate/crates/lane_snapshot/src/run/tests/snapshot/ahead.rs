// A red the record places on the change that edited its file or crate, and that an earlier change of the candidate brought, on real git
// (`snapshot/red/bisect/ahead.rs`): the prefix just before the placed change is red too, so that change lands and the earlier one is
// held out.

use super::*;

// The snapshot's world, its landing red with `said` while the tree holds `rule.txt`, and `more` after its targets.
fn ahead_world(tag: &str, said: &str, more: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replacen("@echo \"land F", &format!("{said}\n\t@echo \"land F"), 1);
    put(&w.clone, "Makefile", &format!("{makefile}{more}"));
    put(&w.clone, "lib/two/held.rs", "held\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the rule's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

fn of(w: &World, event: &str) -> Vec<Value> {
    let lane = w.lane().into_iter();
    lane.filter(|x| x["event"] == event).collect()
}

fn changes(w: &World, event: &str) -> Vec<Value> {
    of(w, event).iter().map(|x| x["change"].clone()).collect()
}

// The targets of the runs made alone, with their prefix lengths.
fn asked(w: &World) -> Vec<(Value, Value)> {
    let done = of(w, "run").into_iter().filter(|x| x["gate"] == "done");
    done.map(|x| (x["k"].clone(), x["targets"].clone()))
        .collect()
}

const PROBE: &str = "rust-test CRATE=lib/two L7R_RUST_FRESH=1";

// A crate red while the tree holds `rule.txt`.
fn crate_world(tag: &str) -> World {
    let w = ahead_world(tag, "@true", "rust-test:\n\t@test ! -f rule.txt\n");
    std::fs::write(w.common.join("phase-T01"), super::super::PHASE).unwrap();
    w
}

// By the crate's own tests.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_crate_s_red_an_earlier_change_brought_holds_that_one_out_and_lands_the_later() {
    let w = crate_world("lane-ahead-crate");
    let rule = w.on_develop("T01", "rule.txt", "1\n");
    let edit = w.on_develop("T02", "lib/two/x.rs", "x\n");
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let spared = of(&w, "spared");
    assert_eq!(spared.len(), 1, "{:?}", w.lane());
    assert_eq!(spared[0]["change"], json!(edit));
    assert_eq!(spared[0]["units"], json!(["lib/two test"]));
    assert_eq!(changes(&w, "eject"), [json!(rule)]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([edit]));
    let probe = |k: usize| (json!(k), json!([PROBE]));
    assert_eq!(asked(&w), [probe(0), probe(1), probe(0)]);
}

// Green just before the change: the red is its own. So it is where that prefix cannot be brought, which shows nothing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_red_the_prefix_before_does_not_show_is_the_change_s_own() {
    let w = crate_world("lane-ahead-own");
    std::fs::rename(w.common.join("phase-T01"), w.common.join("phase-T02")).unwrap();
    let one = w.on_develop("T01", "a.txt", "1\n");
    let edit = w.on_develop("T02", "lib/two/x.rs", "x\n");
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert!(of(&w, "spared").is_empty());
    assert_eq!(changes(&w, "eject"), [json!(edit)]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
    let ks: Vec<Value> = asked(&w).into_iter().map(|x| x.0).collect();
    assert_eq!(ks, [json!(0), json!(1)]);
}

const SAID: &str = "@if [ -f rule.txt ]; then echo 'pipe-race: scripts/tool.sh:6: x'; echo 'hooks-test FAILED: pipe-race'; exit 1; fi";

// By a check's finding in a file, which the whole gate alone answers.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_finding_an_earlier_change_brought_holds_that_one_out_and_lands_the_file_s_editor() {
    let more = format!("done hooks-test:\n\t{SAID}\n");
    let w = ahead_world("lane-ahead-finding", SAID, &more);
    let rule = w.on_develop("T01", "rule.txt", "1\n");
    let edit = w.on_develop("T02", "scripts/tool.sh", "x\n");
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(changes(&w, "spared"), [json!(edit)], "{:?}", w.lane());
    assert_eq!(changes(&w, "eject"), [json!(rule)]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([edit]));
    assert_eq!(asked(&w)[0], (json!(1), json!(["done"])));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_prefix_that_does_not_merge_with_main_spares_nothing() {
    let w = crate_world("lane-ahead-unbrought");
    std::fs::rename(w.common.join("phase-T01"), w.common.join("phase-T02")).unwrap();
    w.on_develop("T01", "m.txt", "ours\n");
    let edit = w.on_develop_all("T02", &[("m.txt", "main\n"), ("lib/two/x.rs", "x\n")]);
    // main takes the same file as T02 leaves it, so the whole merges clean and T01 alone does not
    let at = w.dir.path().join("main-ahead");
    let at = at.to_string_lossy();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    let tree = PathBuf::from(&*at);
    put(&tree, "m.txt", "main\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "main ahead"]);
    git(&tree, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    let _ = step(&lane_of(&w));
    assert!(of(&w, "spared").is_empty());
    assert_eq!(changes(&w, "eject")[0], json!(edit), "{:?}", w.lane());
    let ks: Vec<Value> = asked(&w).into_iter().map(|x| x.0).collect();
    assert_eq!(ks[0], json!(0));
    assert!(!ks.contains(&json!(1)), "{ks:?}");
}

const ROW: &str = "push-checks: f/t2.md:1: no such page";

// A world whose main holds `f/t2.md`, and whose landing, its first pass too, refuses that file while the tree holds `rule.txt` and no
// `f/t3.md`; `make quick` refuses its size while the tree holds `bar.txt`, as the landing's gate does.
fn refusing_world(tag: &str) -> World {
    let refusal = crate::run::bare::row(ROW);
    let refusal = refusal.trim_end().replace('\n', "'; echo '");
    let rule =
        format!("\t@if [ -f rule.txt ] && [ ! -f f/t3.md ]; then echo '{refusal}'; exit 1; fi\n");
    let size = "@if [ -f bar.txt ]; then echo 'md-size: f/t2.md is 21000 bytes, past its bar'; echo 'make quick failed'; exit 1; fi";
    let w = ahead_world(tag, "@true", &format!("quick:\n\t{size}\n"));
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replacen("land:\n", &format!("land:\n{rule}"), 1);
    put(&w.clone, "Makefile", &makefile);
    put(&w.clone, "f/t2.md", "held\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the refusal's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

// The rows asked again of a prefix, and not of the candidate.
fn before(w: &World) -> Vec<Value> {
    let again = of(w, "rows-again").into_iter();
    again.filter(|x| x["k"].is_number()).collect()
}

// The prefix lengths asked of a refusal's rows.
fn rows_asked(w: &World) -> Vec<Value> {
    before(w).iter().map(|x| x["k"].clone()).collect()
}

// A refusal's row that stands before the change it names is traced to the change that brought it, past one that did not.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_an_earlier_change_brought_holds_that_one_out_and_lands_the_file_s_editor() {
    let w = refusing_world("lane-ahead-row");
    let one = w.on_develop("T01", "a.txt", "1\n");
    let rule = w.on_develop("T03", "rule.txt", "1\n");
    let edit = w.on_develop("T02", "f/t2.md", "more\n");
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(changes(&w, "eject"), [json!(rule)], "{:#?}", w.lane());
    assert_eq!(of(&w, "eject")[0]["why"], "refusal");
    assert_eq!(rows_asked(&w), [json!(2), json!(1)]);
    let spared = of(&w, "spared");
    assert_eq!(
        (&spared[0]["change"], &spared[0]["by"]),
        (&json!(edit), &json!(rule))
    );
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one, edit]));
}

// A row that does not stand before its change is that change's own, as is one on a file the change made, for which nothing is asked.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_that_does_not_stand_before_a_change_is_its_own() {
    let w = refusing_world("lane-ahead-row-own");
    let one = w.on_develop("T01", "a.txt", "1\n");
    let edit = w.on_develop_all("T02", &[("f/t2.md", "more\n"), ("rule.txt", "1\n")]);
    let made = w.on_develop("T04", "f/t4.md", "4\n");
    let row = crate::run::bare::row("push-checks: f/t4.md:1: no such page");
    std::fs::write(w.common.join("refuse-T04"), row).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let mut gone = changes(&w, "eject");
    gone.sort_by_key(|x| *x == json!(made));
    assert_eq!(gone, [json!(edit), json!(made)], "{:#?}", w.lane());
    assert_eq!(rows_asked(&w), [json!(1)]);
    assert!(of(&w, "spared").is_empty());
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

// Where the commit that brought the row is no change of the batch, nothing is ejected and the batch ends on it: a filing, named on the
// batch's line; a merge that took main, for which main's repair is filed.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_brought_by_no_change_ejects_nothing() {
    let w = refusing_world("lane-ahead-row-filing");
    w.on_develop("T01", "a.txt", "1\n");
    w.filing("rule.txt", "1\n");
    w.on_develop("T02", "f/t2.md", "more\n");
    step(&lane_of(&w)).unwrap();
    assert!(of(&w, "eject").is_empty(), "{:#?}", w.lane());
    let owed = w.owed();
    assert!(owed.iter().any(|x| x.contains("cannot eject")), "{owed:?}");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_a_merge_brought_files_main_s_repair_and_ejects_nothing() {
    let w = refusing_world("lane-ahead-row-merge");
    w.on_develop("T01", "a.txt", "1\n");
    let at = w.dir.path().join("merging");
    let at = at.to_string_lossy();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    let tree = PathBuf::from(&*at);
    put(&tree, "m.txt", "main\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "main ahead"]);
    git(&tree, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    // the merge that takes main lays the rule itself
    git(&tree, &["checkout", "-q", "--detach", "refs/heads/develop"]);
    git(
        &tree,
        &["merge", "-q", "--no-ff", "--no-commit", "origin/main"],
    );
    put(&tree, "rule.txt", "1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "main taken"]);
    let merge = git(&tree, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/heads/staging"] {
        git(&w.clone, &["update-ref", r, &merge]);
    }
    w.on_develop("T02", "f/t2.md", "more\n");
    step(&lane_of(&w)).unwrap();
    assert!(of(&w, "eject").is_empty(), "{:#?}", w.lane());
    assert_eq!(of(&w, "spared")[0]["by"], json!(merge));
    let filed = repairs::read(&w.common).pop().unwrap();
    assert_eq!(filed["why"], "main", "{filed:?}");
}

// A file past its size bar is asked by `make quick`, which the first pass does not say.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_file_s_size_refused_by_a_bar_an_earlier_change_lowered_holds_that_one_out() {
    let w = refusing_world("lane-ahead-row-size");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let said = "@if [ -f bar.txt ]; then echo 'GATE FAILED: preflight - make quick'; echo 'md-size: f/t2.md is 21400 bytes, past its bar'; exit 1; fi";
    let makefile = makefile.replacen("@echo \"land F", &format!("{said}\n\t@echo \"land F"), 1);
    git(&w.clone, &["checkout", "-q", "--detach", "origin/main"]);
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the size's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    for r in ["refs/heads/develop", "refs/heads/staging"] {
        git(&w.clone, &["update-ref", r, "origin/main"]);
    }
    let bar = w.on_develop("T01", "bar.txt", "1\n");
    let edit = w.on_develop("T02", "f/t2.md", "more\n");
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(changes(&w, "eject"), [json!(bar)], "{:#?}", w.lane());
    let asked = before(&w);
    assert_eq!((asked.len(), &asked[0]["target"]), (1, &json!("quick")));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([edit]));
}

// The rows asked again once a first change is out are traced the same way.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_row_an_ejection_brings_to_light_is_charged_to_the_change_that_brought_it() {
    use std::os::unix::fs::PermissionsExt as _;
    let w = refusing_world("lane-ahead-row-again");
    git(&w.clone, &["checkout", "-q", "--detach", "origin/main"]);
    let launcher = "#!/bin/sh\nif [ -f rule.txt ] && [ ! -f f/t3.md ]; then\n  echo 'sync-with-main: a pointer does not resolve (above) - it said: f/t2.md:1: no such page' >&2; exit 1\nfi\n";
    let rel = "scripts/gates/l7r-gate.sh";
    put(&w.clone, rel, launcher);
    let exec = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(w.clone.join(rel), exec).unwrap();
    git(&w.clone, &["add", "-f", rel]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    for r in ["refs/heads/develop", "refs/heads/staging"] {
        git(&w.clone, &["update-ref", r, "origin/main"]);
    }
    let rule = w.on_develop("T01", "rule.txt", "1\n");
    let edit = w.on_develop("T02", "f/t2.md", "more\n");
    let hid = w.on_develop("T03", "f/t3.md", "3\n");
    let row = crate::run::bare::row("push-checks: f/t3.md:1: no such page");
    std::fs::write(w.common.join("refuse-T03"), row).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(
        changes(&w, "eject"),
        [json!(hid), json!(rule)],
        "{:#?}",
        w.lane()
    );
    assert_eq!(of(&w, "landed")[0]["landed"], json!([edit]));
}

// A prefix that holds no change to land has no first pass to run: the row stays the named change's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_refusal_with_no_change_before_the_one_it_names_is_that_one_s() {
    let w = refusing_world("lane-ahead-row-first");
    w.filing("rule.txt", "1\n");
    let edit = w.on_develop("T02", "f/t2.md", "more\n");
    step(&lane_of(&w)).unwrap();
    assert_eq!(changes(&w, "eject"), [json!(edit)], "{:#?}", w.lane());
    assert!(before(&w).is_empty());
}
