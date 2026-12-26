// A filing's hold holds back only its own changes. A first-pass row a filing answers (here a claim owed its check with none in
// flight, `attribute::filing`) is no change's red. The snapshot batch holds out the changes it names and those built on them - a
// later change whose pick stops without them - and lands every other change in the same run: nothing ejected, no repair filed, the
// held changes still on `staging` for the next snapshot.

use super::*;

// A claims row naming T02's `f/T02-claim.txt` alone (`land`'s `claims_wait.rs`, `claims_cure`), as the landing's first pass says it.
const FILING: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  claims-gate.sh: a claim is owed a check and none is in flight - owed (code changed): f/T02-claim.txt::reach#the-reach. Run `make claims-triage` / `make claims-bundle OWED=1`, dispatch the agent on its MANIFEST, record its reply (`make claims-triaged` / `make claims-checked`) - then run make land again
make: *** [Makefile:662: land] Error 2
";

// T02's change: its own file and the file the claims row names.
fn two(w: &World) -> String {
    w.on_develop_all("T02", &[("f/T02.txt", "2\n"), ("f/T02-claim.txt", "c\n")])
}

fn lines_of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

fn on_main(w: &World, rel: &str) -> bool {
    git(&w.clone, &["fetch", "-q", "origin"]);
    git(&w.clone, &["ls-tree", "--name-only", "-r", "origin/main"])
        .lines()
        .any(|f| f == rel)
}

// A commit of `files` whose parents are `develop`'s tip and then `with` (none: `at` alone, a plain commit on it), made in a tree of its
// own named `name`.
fn made(w: &World, name: &str, at: &str, with: Option<&str>, files: &[(&str, &str)]) -> String {
    let tree = w.dir.path().join(name);
    let path = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &path, at]);
    if let Some(with) = with {
        // the first parent's own text, the test's resolution put over it
        let args = ["merge", "-q", "-s", "ours", "--no-ff", "--no-commit", with];
        git(&tree, &args);
    }
    for (file, text) in files {
        put(&tree, file, text);
    }
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", name]);
    git(&tree, &["rev-parse", "HEAD"])
}

// A hold-out keeps the chain before the held change as it stands, its takings of main included. Here `origin/main` holds copies of
// its own of the filings laid before the held change, and a taking of it into `staging` settled the two. Picked one by one onto
// main without that taking, the filings would stop, the changes over them would be held out with a change they came before, and a
// filing the chain holds only in a merge would be left off the candidate.
#[test]
fn a_hold_out_keeps_the_chain_before_the_held_change_and_what_its_merges_bring() {
    const PLAN: &str = "f/plan.txt";
    let w = world("lane-snapshot-held-out-filings");
    w.staged();
    let takes = |sha: &str| {
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&w.clone, &["update-ref", b, sha]);
        }
    };
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    w.filing(PLAN, "T44\n");
    let one = w.on_develop_all("T01", &[("f/T01.txt", "1\n"), (PLAN, "T44\nT01\n")]);
    let copied = made(&w, "copied", &main, None, &[(PLAN, "T44\nT45\n")]);
    git(
        &w.clone,
        &["push", "-q", "origin", &format!("{copied}:refs/heads/main")],
    );
    git(&w.clone, &["fetch", "-q", "origin"]);
    let all = [(PLAN, "T44\nT45\nT01\n")];
    takes(&made(&w, "taken", &one, Some(&copied), &all));
    let two = two(&w);
    let spec = [("f/clone.txt", "FR-014\n")];
    let clone = made(&w, "clone", &main, None, &spec);
    takes(&made(&w, "filed", &two, Some(&clone), &spec));
    let four = w.on_develop_all(
        "T04",
        &[("f/T04.txt", "4\n"), ("f/clone.txt", "FR-014, T04\n")],
    );
    std::fs::write(w.common.join("refuse-T02"), FILING).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let out = lines_of(&w, "held-out");
    assert_eq!(out[0]["held"], json!([two]), "{:?}", w.lane());
    assert_eq!(out[0]["built_on"], json!([]));
    assert_eq!(lines_of(&w, "landed")[0]["landed"], json!([one, four]));
    // what stands before the held change is the chain's own, never a copy
    let picked = out[0]["picked"].as_array().unwrap();
    assert_eq!(picked.len(), 2, "{picked:?}");
    assert!(w
        .owed()
        .iter()
        .any(|x| x.contains(" landed with 461 T02 held out")));
    assert_eq!(w.origin_holds(PLAN), "T44\nT45\nT01");
    assert_eq!(w.origin_holds("f/clone.txt"), "FR-014, T04");
    assert!(!on_main(&w, "f/T02.txt"));
}

// A change that adds a file into a directory a held change made picks without a stop, git making the directory, so the pick alone
// does not show that it is built on it. Left in, the candidate could hold a crate's directory with one test file and no
// `Cargo.toml`, and every cargo call would be refused. It is built on the held change by what that change made, and leaves with it.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
#[test]
fn a_change_adding_into_a_directory_a_held_change_made_leaves_with_it() {
    let w = world("lane-snapshot-held-out-made");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop_all("T02", &[("n/T02.txt", "2\n"), ("f/T02-claim.txt", "c\n")]);
    let three = w.on_develop("T03", "n/T03.txt", "3\n");
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    std::fs::write(w.common.join("refuse-T02"), FILING).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[0]["built_on"], json!([three]));
    let landed = lines_of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, four]), "{:?}", w.lane());
    assert!(!on_main(&w, "n/T03.txt"));
}
