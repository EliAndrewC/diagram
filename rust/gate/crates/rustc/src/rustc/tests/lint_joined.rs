// A family's lint fix made in one call a pass (`lint/joined.rs`), so that its crates do not each wait their own turn for a build slot.
// The crates that a repair's gate found red in lint are fixed before the others, so that none waits its turn behind crates that were not
// red.

use serde_json::json;

use super::alone::lane;
use super::fakes::{errs, passes, says, Call};
use super::phases::phases;
use super::slot::quick;
use super::*;

// `land` and `lane` of the gate's family and the guard of another, in a repository, run by the fake cargo `cargo`, which is told
// the tree's root.
fn shape(
    cargo: impl Fn(&Path, &Call) -> Ran + Send + Sync + 'static,
) -> (TempDir, Held<World>, TempDir) {
    let root = scratch("rustc-lint-joined");
    for dir in ["gate", "gate/crates/land", "gate/crates/lane", "guard"] {
        let at = root.join("rust").join(dir);
        std::fs::create_dir_all(at.join("src")).unwrap();
        let name = dir.rsplit('/').next().unwrap();
        let manifest = format!("[package]\nname = \"pkg-{name}\"\n");
        std::fs::write(at.join("Cargo.toml"), manifest).unwrap();
        std::fs::write(at.join("src/lib.rs"), "// x\n").unwrap();
    }
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    fakes::held(&root);
    let slots = scratch("rustc-lint-joined-slots");
    let mut world = fakes::world_of(&root, {
        let root = root.to_path_buf();
        move |c| cargo(&root, c)
    });
    world.slots = quick(&slots, 2);
    world.small = lane(&slots, 2);
    (root, world, slots)
}

const LAND: &str = "rust/gate/crates/land";
const LANE: &str = "rust/gate/crates/lane";

fn fix(world: &World, crates: &[&str]) -> crate::Reply {
    dispatch(
        world,
        &own(&["lint", "--fix", "--crate", &crates.join(" ")]),
    )
}

// The cargo calls so far in short: the pass (`fix`, `fix all`, `strict`, `strict all`, `fmt`, a `lib` one so named) and what it was asked of.
fn asked(world: &World) -> Vec<String> {
    let made = calls(world)
        .into_iter()
        .filter(|c| !c.starts_with("--version"));
    made.map(|c| {
        let of = c
            .split(" -p ")
            .skip(1)
            .map(|p| p.split(' ').next().unwrap());
        let mut of = of.collect::<Vec<_>>().join("+");
        if of.is_empty() {
            let at = c.split("/Cargo.toml").next().unwrap();
            of = at.rsplit('/').next().unwrap().to_owned();
        }
        let kind = match (c.starts_with("fmt"), c.contains("--fix")) {
            (true, _) => "fmt",
            (_, true) => "fix",
            _ => "strict",
        };
        let all = if c.contains("--all-features") {
            " all"
        } else {
            ""
        };
        let lib = if c.contains("--lib") { " lib" } else { "" };
        format!("{kind}{all}{lib} {of}")
    })
    .collect()
}

fn lib(root: &Path, krate: &str) -> String {
    std::fs::read_to_string(root.join(krate).join("src/lib.rs")).unwrap()
}

// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_family_is_fixed_and_linted_by_one_call_a_pass_and_each_crate_s_own_lint_compiles_nothing() {
    let (root, world, _slots) = shape(|_, c| passes(c));
    let done = fix(&world, &[LAND, LANE, "rust/guard"]);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let both = "pkg-land+pkg-lane";
    let joined = [
        format!("fix {both}"),
        format!("fix all {both}"),
        "fmt land".to_owned(),
        "fmt lane".to_owned(),
        format!("strict {both}"),
        format!("strict all {both}"),
    ];
    let alone = [
        "strict land",
        "strict all land",
        "strict lane",
        "strict all lane",
    ];
    // the guard, alone of its family, has no joined call
    let guard = [
        "fix guard",
        "fix all guard",
        "fmt guard",
        "strict guard",
        "strict all guard",
    ];
    assert_eq!(
        asked(&world),
        [&joined[..], &own(&alone), &own(&guard)].concat()
    );
    for krate in [LAND, LANE] {
        let line = format!("lint --fix on {krate}: clippy's machine fixes applied, then formatted, and the crate lints clean");
        assert!(done.stdout.contains(&line), "{}", done.stdout);
    }
    let lines = phases(&root);
    let of = |step: &str| {
        lines
            .iter()
            .filter(|l| l["step"] == step)
            .cloned()
            .collect::<Vec<_>>()
    };
    // the family's line, and its crates' own asks told nothing to compile: the guard's two calls alone stood in the lane
    let family = of("lint-joined");
    assert_eq!(family.len(), 1);
    assert_eq!(
        (&family[0]["crates"], &family[0]["code"]),
        (&json!([LAND, LANE]), &json!(0))
    );
    let nothing = of("slot-tell").iter().filter(|l| l["code"] == 2).count();
    assert_eq!(nothing, 4);
    assert!(of("slot-small")
        .iter()
        .all(|l| l["crates"][0] == "rust/guard"));
    // each crate's green is its own: nothing is asked of clippy again
    let before = asked(&world).len();
    assert_eq!(fix(&world, &[LAND, LANE]).code, 0);
    assert_eq!(asked(&world)[before..], ["fmt land", "fmt lane"]);
}

// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_joined_fix_that_breaks_a_build_is_put_back_and_the_crate_that_broke_it_names_itself() {
    let (root, world, _slots) = shape(|root, c| {
        if c.is("", &["--fix", "pkg-land"]) {
            std::fs::write(root.join(LAND).join("src/lib.rs"), "// broken\n").unwrap();
            // the builder's edit of the other crate, made while the joined pass compiles: cargo does not name it
            std::fs::write(root.join(LANE).join("src/lib.rs"), "// edited\n").unwrap();
            return errs(101, "       Fixed crates/land/src/lib.rs (1 fix)\n");
        }
        if c.is("", &["--fix", "/lane/Cargo.toml"]) {
            return errs(101, "error[E0432]: lane\n");
        }
        says(0, "")
    });
    let done = fix(&world, &[LAND, LANE]);
    assert_eq!(done.code, 1);
    assert_eq!(asked(&world)[..2], ["fix pkg-land+pkg-lane", "fix land"]);
    assert_eq!(lib(&root, LAND), "// x\n");
    assert_eq!(lib(&root, LANE), "// edited\n");
    assert!(
        done.stdout.contains(&format!("lint --fix on {LAND}: ")),
        "{}",
        done.stdout
    );
    assert!(
        done.stderr
            .contains(&format!("FAILED on {LANE} (clippy exit 101")),
        "{}",
        done.stderr
    );
    assert!(!done.stderr.contains(LAND), "{}", done.stderr);
    let named = format!("rust-checks: lint --fix: a joined fix undone; left as edited meanwhile: {LANE}/src/lib.rs\n");
    assert!(done.stderr.contains(&named), "{}", done.stderr);
}

// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_joined_format_that_fails_leaves_each_crate_to_its_own_turn() {
    let (_root, world, _slots) = shape(|_, c| says(i32::from(c.is("fmt", &["/lane/"])), ""));
    let done = fix(&world, &[LAND, LANE]);
    assert_eq!(done.code, 1);
    let made = asked(&world);
    assert_eq!(made[2..5], ["fmt land", "fmt lane", "fix land"]);
    assert!(
        done.stderr
            .contains(&format!("FAILED on {LANE} (format exit 1")),
        "{}",
        done.stderr
    );
}

// A lint no machine mends: the joined lint says nothing of its own, the red crate alone is named, and its fixes stay.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_red_joined_lint_names_the_red_crate_alone_and_keeps_its_fixes() {
    let (root, world, _slots) = shape(|root, c| {
        let named = c.is("", &["pkg-lane"]);
        if named && c.is("", &["--fix"]) {
            std::fs::write(root.join(LANE).join("src/lib.rs"), "// fixed\n").unwrap();
        } else if c.is("", &["-D warnings"]) && (named || c.is("", &["/lane/Cargo.toml"])) {
            return errs(101, "error: too many lines\n");
        }
        says(0, "")
    });
    let done = fix(&world, &[LAND, LANE]);
    assert_eq!(done.code, 1);
    let said =
        "still red under -D warnings after the fixes: clippy exit 101)\nerror: too many lines";
    assert!(
        done.stderr.contains(&format!("FAILED on {LANE} ({said}")),
        "{}",
        done.stderr
    );
    assert_eq!(done.stderr.matches("too many lines").count(), 1);
    assert_eq!(lib(&root, LANE), "// fixed\n");
    // each crate fixed once, by the joined call
    assert!(!asked(&world)
        .iter()
        .any(|c| c == "fix land" || c == "fix lane"));
    // the family's second pass is asked all the same, for the crates that are not red
    assert!(asked(&world).contains(&"strict all pkg-land+pkg-lane".to_owned()));
    assert!(calls(&world).iter().any(|c| c.contains("--keep-going")));
}

#[test]
fn the_third_pass_is_asked_of_the_crate_that_names_itself_alone() {
    let (root, world, _slots) = shape(|_, c| passes(c));
    let manifest =
        "[package]\nname = \"pkg-lane\"\n[dev-dependencies]\npkg-lane = { path = \".\" }\n";
    std::fs::write(root.join(LANE).join("Cargo.toml"), manifest).unwrap();
    assert_eq!(fix(&world, &[LAND, LANE]).code, 0);
    let third: Vec<String> = asked(&world)
        .into_iter()
        .filter(|c| c.contains("lib"))
        .collect();
    assert_eq!(
        third,
        ["fix lib pkg-lane", "strict lib pkg-lane", "strict lib lane"]
    );
}

// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_fresh_run_joins_nothing() {
    let (_root, mut world, _slots) = shape(|_, c| passes(c));
    world.no_reuse = true;
    assert_eq!(fix(&world, &[LAND, LANE]).code, 0);
    assert!(!asked(&world).iter().any(|c| c.contains('+')));
}

#[test]
fn the_crates_the_held_repair_s_gate_found_red_in_lint_are_fixed_first() {
    let (root, world, _slots) = shape(|_, c| passes(c));
    let (at, since) = (&*root, "2026-12-20T11:23:26Z");
    let put = |file: &str, v: serde_json::Value| {
        let file = root.join(".git").join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, format!("{v}\n")).unwrap();
    };
    let held = json!({"tree": at, "feature": "494", "tasks": ["T48"], "since": since});
    put("builder-pool.json", json!({"trees": [held]}));
    put(
        "builder-pool.log",
        json!({"utc": since, "event": "brief", "tree": at, "repair": "r662"}),
    );
    let units = [
        "rust/guard lint",
        "rust/gate/crates/lane lint",
        "rust/gate/crates/land cover-run",
    ];
    put(
        "karo-lane/repairs.jsonl",
        json!({"utc": since, "repair": "r662", "kind": "fixup", "batch": "lane-626", "units": units}),
    );
    let done = fix(&world, &[LAND, LANE, "rust/guard"]);
    let turns: Vec<&str> = done
        .stdout
        .lines()
        .filter_map(|l| {
            l.strip_prefix("rust-checks: lint --fix on ")?
                .split(':')
                .next()
        })
        .collect();
    assert_eq!(turns, [LANE, "rust/guard", LAND], "{}", done.stdout);
}
