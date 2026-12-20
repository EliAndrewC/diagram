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
[ -f "$d/red" ] && case "$*" in *"$(cat "$d/red")"*) echo 'error[E0308]: mismatched types' >&2; exit 101;; esac
case "$1 $2" in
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
    let slots = scratch("rustc-joined-slots");
    let here = || World {
        cargo: world.cargo.clone(),
        path_dir: world.path_dir.clone(),
        target: world.target.clone(),
        no_reuse: fresh,
        slots: quick(&slots, 2),
        small: lane(&slots, 2),
        ..part_of(root)(Vec::new())
    };
    let before = calls(world).len();
    let taker = super::runlock::taker(std::process::id().into(), 60_000);
    let args = own(&["test", "--dependents", "--crate", "rust/gate/crates/plan"]);
    let done = crate::rustc::checks(&args, "test", &here, &taker);
    let made = calls(world).split_off(before);
    let builds = made
        .iter()
        .filter(|c| c.starts_with("test --no-run"))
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
