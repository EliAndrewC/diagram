// The dependents' test builds joined (497 T67, `kept/joined.rs`): r659's 26 dependents each ran in a run of their own, one cargo call
// and one reading of the tree a crate, 1,325 s on 2026-12-20.

use super::alone::lane;
use super::phases::phases;
use super::reach::part_of;
use super::slot::quick;
use super::*;
use crate::Reply;

// A fake cargo: a joined build (`-p`) says it compiled, a crate's own names its library's test binary; `$RED` a word that fails a call.
const CARGO: &str = r#"d="$(dirname "$0")"; for m in "$@"; do :; done; c="$(basename "$(dirname "$m")")"
[ -f "$d/held" ] && case "$*" in *guard*) i=0; until grep -q '^exe land-lib' "$d/calls"; do i=$((i+1))
  [ $i -gt 1000 ] && { echo 'the gate tests wait for this build' >&2; exit 101; }; sleep 0.01; done;; esac
[ -f "$d/red" ] && case "$*" in *"$(cat "$d/red")"*) echo 'error[E0308]: mismatched types' >&2; exit 101;; esac
case "$1 $2" in
  "check --all-targets") echo '{"reason":"compiler-artifact","package_id":"x","fresh":false}';;
  "test --no-run") echo '{"reason":"compiler-artifact","package_id":"x","fresh":false,"executable":"'"$d/$c"'-lib","target":{"kind":["lib"],"name":"x"}}';;
esac
exit 0"#;

const PLAN: &str = "pub fn held(x: u8) -> bool {\n    x > 1\n}\n";

// `plan`; `land` and `lane` of its family and the guard of another, each with one test that reaches `held` and one that does not.
fn shape() -> (TempDir, Held<World>) {
    let root = scratch("rustc-joined");
    let make = |dir: &str, deps: &str, lib: &str| {
        std::fs::create_dir_all(root.join(format!("rust/{dir}/src"))).unwrap();
        let name = dir.rsplit('/').next().unwrap();
        let manifest = format!("[package]\nname = \"pkg-{name}\"\n[dependencies]\n{deps}");
        std::fs::write(root.join(format!("rust/{dir}/Cargo.toml")), manifest).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/src/lib.rs")), lib).unwrap();
    };
    let tests = |name: &str| {
        format!("#[cfg(test)]\nmod tests {{\n    #[test]\n    fn {name}() {{\n        assert!(plan::held(2));\n    }}\n\n    #[test]\n    fn plain() {{}}\n}}\n")
    };
    make("gate", "", "pub fn gate() {}\n");
    make("gate/crates/plan", "", PLAN);
    let plan = "plan = { path = \"../plan\" }\n";
    make("gate/crates/land", plan, &tests("lands"));
    make("gate/crates/lane", plan, &tests("lanes"));
    let plan = "plan = { path = \"../gate/crates/plan\" }\n";
    make("guard", plan, &tests("guards"));
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    for words in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-qm", "shape"],
    ] {
        let mut git = Command::new("git");
        git.arg("-C").arg(&*root);
        git.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
        git.args(["-c", "core.hooksPath=/dev/null"]).args(words);
        assert!(git.status().unwrap().success());
    }
    let world = world_with(&root, CARGO);
    for c in ["land", "lane", "guard"] {
        test_binary(&world.target.join(format!("{c}-lib")), c);
    }
    (root, world)
}

fn plan(root: &Path, text: &str) {
    std::fs::write(root.join("rust/gate/crates/plan/src/lib.rs"), text).unwrap();
}

// `test --dependents` over `plan` as the command line runs it: its reply, the builds asked (the packages a joined one names, else the
// crate's directory), and each test binary's run with its filters.
fn ran(root: &Path, world: &World, fresh: bool) -> (Reply, Vec<String>, Vec<String>) {
    asked(root, world, fresh, ("test", "test --no-run"))
}

// A plain `test` over `land`, `lane` and the guard, as the correctness tier's `rust-changed` runs its crates, `critical` or not.
fn plain(root: &Path, world: &World, critical: usize) -> (Reply, Vec<String>, Vec<String>) {
    let args = own(&[
        "test",
        "--crate",
        "rust/gate/crates/land",
        "--crate",
        "rust/gate/crates/lane",
        "--crate",
        "rust/guard",
    ]);
    run_as(root, world, (false, critical), (&args, "test --no-run"))
}

// `ran` for either step of the dependents: `cmd`, its cargo calls those opening with `opens`.
fn asked(
    root: &Path,
    world: &World,
    fresh: bool,
    (cmd, opens): (&str, &str),
) -> (Reply, Vec<String>, Vec<String>) {
    let args = own(&[cmd, "--dependents", "--crate", "rust/gate/crates/plan"]);
    run_as(root, world, (fresh, 0), (&args, opens))
}

// The command line `args` over a world `fresh` or not, `critical` slots its own.
fn run_as(
    root: &Path,
    world: &World,
    (fresh, critical): (bool, usize),
    (args, opens): (&[String], &str),
) -> (Reply, Vec<String>, Vec<String>) {
    let slots = root.join(".git/slots");
    std::fs::create_dir_all(&slots).unwrap();
    let here = || World {
        cargo: world.cargo.clone(),
        path_dir: world.path_dir.clone(),
        target: world.target.clone(),
        no_reuse: fresh,
        slots: quick(&slots, 2),
        small: lane(&slots, 2),
        critical: crate::rustc::slot::Slots {
            stem: "critical",
            ..quick(&slots, critical)
        },
        ..part_of(root)(Vec::new())
    };
    let before = calls(world).len();
    let taker = super::runlock::taker(std::process::id().into(), 60_000);
    let done = crate::rustc::checks(args, &args[0], &here, &taker);
    let made = calls(world).split_off(before);
    let builds = made
        .iter()
        .filter(|c| c.starts_with(opens))
        .map(|c| {
            let packages: Vec<&str> = c.split(" -p ").skip(1).collect();
            let crate_of = || c.rsplit('/').nth(1).unwrap().to_owned();
            if packages.is_empty() {
                return crate_of();
            }
            let named = packages.join("+");
            named.split(" --").next().unwrap().to_owned()
        })
        .collect();
    let mut exes: Vec<String> = made
        .iter()
        .filter_map(|c| c.strip_prefix("exe "))
        .map(|c| c.replace(" -Z unstable-options --report-time", ""))
        .collect();
    exes.sort();
    (done, builds, exes)
}

const EACH: [&str; 3] = [
    "guard-lib tests::guards",
    "land-lib tests::lands",
    "lane-lib tests::lanes",
];

#[test]
fn a_family_s_test_binaries_build_in_one_call_and_each_crate_runs_its_own_filters() {
    let (root, world) = shape();
    plan(&root, "pub fn held(x: u8) -> bool {\n    x > 0\n}\n");
    let (done, builds, exes) = ran(&root, &world, false);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    // the guard, alone of its family, has no joined build
    assert_eq!(builds, ["pkg-land+pkg-lane", "land", "lane", "guard"]);
    assert_eq!(exes, EACH);
    for (krate, test) in [("land", "lands"), ("lane", "lanes")] {
        let line = format!("test ONLY \"tests::{test}\" on rust/gate/crates/{krate}: ");
        assert!(done.stdout.contains(&line), "{}", done.stdout);
    }
    let lines = phases(&root);
    // told nothing to compile after it: no slot and no token
    let told: Vec<String> = lines
        .iter()
        .filter(|l| l["step"] == "slot-tell")
        .map(|l| format!("{} {}", l["crates"][0].as_str().unwrap(), l["code"]))
        .collect();
    let own_asks = &told[3..];
    assert_eq!(own_asks[0], "rust/gate/crates/land 2", "{told:?}");
    assert_eq!(own_asks[1], "rust/gate/crates/lane 2", "{told:?}");
    let joined = lines.iter().find(|l| l["step"] == "build").unwrap();
    assert_eq!(
        (joined["crates"].as_array().unwrap().len(), &joined["code"]),
        (2, &serde_json::json!(0))
    );
    // each crate's pass is its own: again, nothing builds or runs; with one crate moved, that crate alone
    let (again, builds, exes) = ran(&root, &world, false);
    assert_eq!((again.code, builds.len(), exes.len()), (0, 0, 0));
    let land = root.join("rust/gate/crates/land/src/lib.rs");
    let text = std::fs::read_to_string(&land).unwrap();
    std::fs::write(&land, format!("{text}pub fn more() {{}}\n")).unwrap();
    let (_, builds, exes) = ran(&root, &world, false);
    assert_eq!((builds, exes), (own(&["land"]), own(&EACH[1..2])));
}

#[test]
fn a_red_joined_build_leaves_each_crate_to_its_own_and_the_red_one_names_itself() {
    let (root, world) = shape();
    plan(&root, "pub fn held(x: u8) -> bool {\n    x > 0\n}\n");
    std::fs::write(world.target.join("red"), "lane").unwrap();
    let (done, builds, exes) = ran(&root, &world, false);
    assert_eq!(done.code, 1);
    assert_eq!(builds[..3], ["pkg-land+pkg-lane", "land", "lane"]);
    assert!(exes.contains(&EACH[1].to_owned()), "{exes:?}");
    let why = done.stderr;
    assert!(
        why.contains("test FAILED on rust/gate/crates/lane"),
        "{why}"
    );
    assert!(
        why.contains("E0308") && !why.contains("crates/land\n"),
        "{why}"
    );
}

#[test]
fn a_change_no_test_can_be_followed_from_joins_the_builds_and_runs_each_crate_whole() {
    let (root, world) = shape();
    plan(&root, &format!("{PLAN}std::thread_local!();\n"));
    let (done, builds, exes) = ran(&root, &world, false);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(builds[0], "pkg-land+pkg-lane");
    assert_eq!(exes, ["guard-lib", "land-lib", "lane-lib"]);
    assert!(root.join(".git/rust-checks/test-land").exists());
}

// A fresh run reads no kept key, so each crate's build is asked as before.
#[test]
fn a_fresh_run_joins_nothing() {
    let (root, world) = shape();
    plan(&root, "pub fn held(x: u8) -> bool {\n    x > 0\n}\n");
    let (_, builds, _) = ran(&root, &world, true);
    assert_eq!(builds, ["land", "lane", "guard"]);
}

// Catches a promotion's test run going back in line for a compile place at every crate (check-3587, 2026-12-22: 13 of 16 builds).
#[test]
fn a_promotion_s_test_builds_are_one_call_a_family_and_a_builder_s_are_not() {
    let (root, world) = shape();
    let (done, builds, exes) = plain(&root, &world, 1);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(builds, ["pkg-land+pkg-lane", "land", "lane", "guard"]);
    // every crate's tests whole, by its own run
    assert_eq!(exes, ["guard-lib", "land-lib", "lane-lib"]);
    // one take of the critical slot a build that compiles, none for a crate the joined build made
    let holds = std::fs::read_to_string(root.join(".git/slots/holds.jsonl")).unwrap();
    let taken = holds.matches(r#""slot":"critical""#).count();
    assert_eq!(taken, 2, "{holds}");
    // a critical run over one family has no second build to test beside: built, then tested
    let (root, world) = shape();
    let (land, lane) = ("rust/gate/crates/land", "rust/gate/crates/lane");
    let args = own(&["test", "--crate", land, "--crate", lane]);
    let (done, builds, exes) = run_as(&root, &world, (false, 1), (&args, "test --no-run"));
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(builds, ["pkg-land+pkg-lane", "land", "lane"]);
    assert_eq!(exes, ["land-lib", "lane-lib"]);
    // a builder's own run of the same crates keeps the short lane, crate by crate
    let (root, world) = shape();
    let (_, builds, _) = plain(&root, &world, 0);
    assert_eq!(builds, ["land", "lane", "guard"]);
}

// `shape` with a second crate in the guard's family, so a promotion joins a build in each of the two.
fn two_families() -> (TempDir, Held<World>) {
    let (root, world) = shape();
    let dir = root.join("rust/guard/crates/hooks");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"pkg-hooks\"\n").unwrap();
    std::fs::write(dir.join("src/lib.rs"), "pub fn hooks() {}\n").unwrap();
    test_binary(&world.target.join("hooks-lib"), "hooks");
    (root, world)
}

// A promotion's `test` over all four crates.
fn promoted(root: &Path, world: &World) -> (Reply, Vec<String>, Vec<String>) {
    let crates = [
        "rust/gate/crates/land",
        "rust/gate/crates/lane",
        "rust/guard",
        "rust/guard/crates/hooks",
    ];
    let args: Vec<&str> = std::iter::once("test")
        .chain(crates.iter().flat_map(|c| ["--crate", *c]))
        .collect();
    run_as(root, world, (false, 1), (&own(&args), "test --no-run"))
}

// Catches a promotion whose first tests wait for every family's build (check-3717, 2026-12-23: 3 minutes): the guard's build here ends
// only once a gate test has run.
#[test]
fn a_promotion_s_first_family_is_tested_while_the_second_builds() {
    let (root, world) = two_families();
    std::fs::write(world.target.join("held"), "").unwrap();
    let (done, builds, exes) = promoted(&root, &world);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    let joined = ["pkg-land+pkg-lane", "land", "lane"];
    assert_eq!(builds[..3], joined);
    assert_eq!(builds[3..], ["pkg-guard+pkg-hooks", "guard", "hooks"]);
    assert_eq!(exes, ["guard-lib", "hooks-lib", "land-lib", "lane-lib"]);
    // both joined builds passed: the guard's saw a gate test begin before it ended
    let codes: Vec<String> = phases(&root)
        .iter()
        .filter(|l| l["step"] == "build" && l["crates"].as_array().unwrap().len() == 2)
        .map(|l| l["code"].to_string())
        .collect();
    assert_eq!(codes, ["0", "0"]);
    // the crates' lines in their own order, whichever ended first
    let said: Vec<&str> = done
        .stdout
        .lines()
        .filter_map(|l| l.strip_prefix("rust-checks: test on ")?.split(':').next())
        .collect();
    let crates = ["gate/crates/land", "gate/crates/lane"];
    let crates = crates.iter().chain(&["guard", "guard/crates/hooks"]);
    let crates: Vec<String> = crates.map(|c| format!("rust/{c}")).collect();
    assert_eq!(said, crates, "{}", done.stdout);
    // each pass is kept: again, nothing builds or runs
    let (again, builds, exes) = promoted(&root, &world);
    assert_eq!((again.code, builds.len(), exes.len()), (0, 0, 0));
}

// Catches a red lost in either half: a test of the family run beside the build, a test of the last, and a build of the last.
#[test]
fn a_red_in_either_half_of_a_promotion_s_tests_is_the_run_s() {
    for (red, crate_of) in [
        ("land", "gate/crates/land"),
        ("hooks", "guard/crates/hooks"),
    ] {
        let (root, world) = two_families();
        let exe = world.target.join(format!("{red}-lib"));
        crate::write_executable(&exe, "#!/bin/sh\necho boom; exit 101\n");
        let (done, _, exes) = promoted(&root, &world);
        assert_eq!((done.code, exes.len()), (1, 3), "{red}: {exes:?}");
        let why = format!("test FAILED on rust/{crate_of}\nboom");
        assert!(done.stderr.contains(&why), "{}", done.stderr);
        assert!(done.stderr.contains("1 crate(s) failed test"));
    }
    let (root, world) = two_families();
    std::fs::write(world.target.join("red"), "hooks").unwrap();
    let (done, _, exes) = promoted(&root, &world);
    assert_eq!(done.code, 1);
    assert_eq!(exes, ["guard-lib", "land-lib", "lane-lib"]);
    let why = "test FAILED on rust/guard/crates/hooks\n";
    assert!(
        done.stderr.contains(why) && done.stderr.contains("E0308"),
        "{}",
        done.stderr
    );
}

// Catches a panic in one half swallowed, or the run left waiting on the other: the tests given before it still end, and it is the run's.
#[test]
fn a_panic_while_the_second_family_builds_ends_the_run() {
    let (_root, world) = two_families();
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::rustc::side::tests_beside(&world, 4, |_| panic!("the build's half"))
    }));
    let why = ran.map(|((), _)| ()).unwrap_err();
    assert_eq!(why.downcast_ref(), Some(&"the build's half"));
}

// Catches a red crate hidden, or a green one blamed, by the promotion's joined build.
#[test]
fn a_promotion_s_red_joined_build_leaves_the_red_crate_to_name_itself() {
    let (root, world) = shape();
    std::fs::write(world.target.join("red"), "lane").unwrap();
    let (done, builds, exes) = plain(&root, &world, 1);
    assert_eq!(done.code, 1);
    assert_eq!(builds[..3], ["pkg-land+pkg-lane", "land", "lane"]);
    assert!(exes.contains(&"land-lib".to_owned()), "{exes:?}");
    let why = done.stderr;
    assert!(
        why.contains("test FAILED on rust/gate/crates/lane\n"),
        "{why}"
    );
    assert!(
        !why.contains("test FAILED on rust/gate/crates/land\n"),
        "{why}"
    );
}

// `check --dependents`, the step before the tests (497 T76): a day's steps waited 40,843 s for tokens, crate by crate.
const CHECK: (&str, &str) = ("check", "check --all-targets");

// `plan` with a function added that no dependent's test reaches: a change to `held` is reached by every dependent's test, whose
// step's build compiles them, so the check leaves them all to it (501 T06, `dependents.rs`'s `untested`).
fn unreached(root: &Path) {
    plan(
        root,
        &format!("{PLAN}\npub fn unread() -> u8 {{\n    1\n}}\n"),
    );
}

#[test]
fn a_family_s_compiles_are_one_call_and_each_crate_s_own_after_it_has_nothing_to_compile() {
    let (root, world) = shape();
    unreached(&root);
    let (done, compiles, _) = asked(&root, &world, false, CHECK);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    // catches a crate left to its own wait, and a pass taken from its family's call alone
    assert_eq!(compiles.len(), 4, "{compiles:?}");
    assert_eq!(compiles[0], "pkg-land+pkg-lane");
    let lines = phases(&root);
    let joined = lines.iter().find(|l| l["step"] == "check").unwrap();
    assert_eq!(joined["crates"].as_array().unwrap().len(), 2);
    assert_eq!(
        (&joined["code"], &joined["compiled"]),
        (&0.into(), &1.into())
    );
    for krate in ["land", "lane"] {
        let at = format!("rust/gate/crates/{krate}");
        let told = lines
            .iter()
            .rfind(|l| l["step"] == "slot-tell" && l["crates"][0] == *at)
            .unwrap();
        assert_eq!(told["code"], 2, "{told}");
    }
    let (again, compiles, _) = asked(&root, &world, false, CHECK);
    assert_eq!((again.code, compiles.len()), (0, 0));
}

#[test]
fn a_red_joined_compile_leaves_the_red_crate_to_name_itself() {
    let (root, world) = shape();
    unreached(&root);
    std::fs::write(world.target.join("red"), "lane").unwrap();
    let (done, compiles, _) = asked(&root, &world, false, CHECK);
    assert_eq!((done.code, compiles.len()), (1, 4), "{compiles:?}");
    let why = done.stderr;
    assert!(
        why.contains("check FAILED on rust/gate/crates/lane"),
        "{why}"
    );
    assert!(!why.contains("FAILED on rust/gate/crates/land"), "{why}");
}

#[test]
fn a_fresh_run_s_compiles_are_not_joined() {
    let (root, world) = shape();
    unreached(&root);
    let (_, compiles, _) = asked(&root, &world, true, CHECK);
    assert!(!compiles.iter().any(|c| c.contains('+')), "{compiles:?}");
    assert_eq!(compiles.len(), 3);
}
