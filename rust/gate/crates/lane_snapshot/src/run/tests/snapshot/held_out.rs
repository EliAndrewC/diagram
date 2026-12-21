// A FILING'S HOLD HOLDS BACK ONLY ITS OWN CHANGES (feature 468 T164, T176; batch lane-170 at 04:05Z on 2026-12-05): a first-pass
// row a filing answers (here a claim owed its check with none in flight, `attribute::filing`) is no change's red. The snapshot batch
// holds out the changes it names and those built on them - a later change whose pick stops without them - and lands every other
// change in the same run: nothing ejected, no repair filed, the held changes still on `staging` for the next snapshot. T164 met it
// on a tick refused for an open arbiter fix, a row a lane batch's landing no longer writes (486 T07); 486 T20 re-pointed these cases.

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

#[test]
fn a_filing_s_hold_holds_out_its_change_and_those_built_on_it_and_the_rest_lands_in_the_same_run() {
    let w = world("lane-snapshot-held-out");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = two(&w);
    // T03 is built on T02: it edits the file T02 made
    let three = w.on_develop("T03", "f/T02.txt", "2 and 3\n");
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    std::fs::write(w.common.join("refuse-T02"), FILING).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // nothing ejected and no repair filed: the hold is no change's red
    assert!(lines_of(&w, "eject").is_empty(), "{:?}", w.lane());
    assert!(repairs::read(&w.common).is_empty());
    // T01 and T04 landed in the batch's one run, after T02 and T03 in the chain notwithstanding
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one, four]));
    assert!(on_main(&w, "f/T01.txt") && on_main(&w, "f/T04.txt"));
    assert!(!on_main(&w, "f/T02.txt"));
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .contains("- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n"));
    // the held-out line names T02 and T03, built on it
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[0]["built_on"], json!([three]));
    // staging keeps the held code with main taken into it, and the held changes' done refs stand for the next snapshot
    assert!(w.holds_main("refs/heads/staging"));
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:f/T02.txt"]),
        "2 and 3"
    );
    for t in ["T02", "T03"] {
        assert!(!git(
            &w.clone,
            &[
                "rev-parse",
                "-q",
                "--verify",
                &format!("refs/l7r/done/461-{t}")
            ]
        )
        .is_empty());
    }
    // ONE owed line names the held changes, the one built on them and the row
    let said: Vec<String> = w
        .owed()
        .into_iter()
        .filter(|x| x.contains("held out"))
        .collect();
    assert_eq!(said.len(), 1, "{:?}", w.owed());
    assert!(said[0].contains("461 T02 T03 held out"), "{said:?}");
    assert!(said[0].contains("a claim is owed"), "{said:?}");
    // the claim checked, the next snapshot lands the two held changes
    std::fs::remove_file(w.common.join("refuse-T02")).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(git(&w.clone, &["show", "origin/main:f/T02.txt"]), "2 and 3");
    assert!(lines_of(&w, "eject").is_empty());
}

// Two filing holds met one after the other in one run: the second holds its change out beside the first's, and the rest lands.
#[test]
fn a_second_filing_hold_in_the_same_run_holds_its_change_out_beside_the_first_s() {
    let w = world("lane-snapshot-held-out-twice");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = two(&w);
    let four = w.on_develop_all("T04", &[("f/T04.txt", "4\n"), ("f/T04-claim.txt", "c\n")]);
    std::fs::write(w.common.join("refuse-T02"), FILING).unwrap();
    std::fs::write(
        w.common.join("refuse-T04"),
        FILING.replace("T02-claim", "T04-claim"),
    )
    .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(lines_of(&w, "eject").is_empty(), "{:?}", w.lane());
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one]));
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 2, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[1]["held"], json!([four]));
    let said: Vec<String> = w
        .owed()
        .into_iter()
        .filter(|x| x.contains("held out"))
        .collect();
    assert_eq!(said.len(), 1, "{:?}", w.owed());
    assert!(said[0].contains("461 T02 T04 held out"), "{said:?}");
}

// A RED AFTER A HOLD-OUT IS BISECTED OVER THE PICKED COMMITS (468 T170): the candidate a hold-out formed again holds cherry-picked
// copies of the batch's changes, whose shas no hand-in names, so the bisection read every prefix as holding no change and ended on
// the bad change's copy as a commit it cannot eject. Each copy is read as the change it was picked from: the bad change is ejected,
// the green prefix lands and the rest runs on.
#[test]
fn a_red_after_a_hold_out_is_bisected_over_the_picked_commits_and_ejects_its_change() {
    let w = world("lane-snapshot-held-out-red");
    // red while the tree holds a `bad` path - in the landing after its refusals (so the hold is met first) and in a prefix's gate
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let red = "\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]";
    let bad = super::red::BAD;
    let makefile = makefile.replacen(red, &format!("{bad}{red}"), 1);
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{bad}"));
    git(&w.clone, &["commit", "-qam", "the bad paths' stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = two(&w);
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    let five = w.on_develop("T05", "f/T05.txt", "5\n");
    std::fs::write(w.common.join("refuse-T02"), FILING).unwrap();
    std::fs::write(w.common.join("bad"), "f/T04.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        lines_of(&w, "held-out")[0]["held"],
        json!([two]),
        "{:?}",
        w.lane()
    );
    // the bad change is ejected by its own hand-in's sha, never read as a commit the tier cannot eject
    let said = w.owed().join("\n");
    assert!(!said.contains("which it cannot eject"), "{said}");
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["ejected"], json!([four]), "{said}");
    assert_eq!(landed[0]["landed"], json!([one, five]), "{said}");
    assert!(on_main(&w, "f/T01.txt") && on_main(&w, "f/T05.txt"));
    assert!(!on_main(&w, "f/T02.txt") && !on_main(&w, "f/T04.txt"));
    // the held-out line pairs each picked copy with the change it was picked from
    let picked = &lines_of(&w, "held-out")[0]["picked"];
    assert!(picked
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p[0] == json!(four)));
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

// 497 T62 (lane-621, 2026-12-20): `origin/main` held the filings laid before the held change as copies of its own, and a taking of it
// into `staging` settled the two. Picked one by one onto main without that taking, the filings stopped and the changes over them were
// held out with a change they came before; and a filing the chain held only in a merge, the clone's, was left off the candidate.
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

// REPAIR r674 (lane-628, 2026-12-20): a change that adds a file into a directory a held change made picks without a stop, git making
// the directory, so the pick alone never read it as built on - lane-628's candidate held a crate directory with one test file and no
// `Cargo.toml`, every cargo call refused. It is built on the held change by what that change made, and leaves with it.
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
