//! THE LANE'S LINT FIX (feature 468 T73): `l7r-gate rust lint --fix --crate DIR...` runs every lint pass of each crate with clippy's
//! `--fix`, then formats it, one crate after another; a crate whose fix fails is red and the next is still fixed.

use super::{calls, dispatch, parse, two_crates, world_with};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

/// The fake cargo's calls past its `--version` asks, each up to its manifest, with the crate it named.
fn asked(world: &crate::rustc::World) -> Vec<String> {
    calls(world)
        .iter()
        .filter(|c| !c.starts_with("--version"))
        .map(|c| {
            let (head, rest) = c.split_once(" --manifest-path ").unwrap_or((c, ""));
            let named = rest.split("/rust/").nth(1).unwrap_or("").split('/').next();
            format!("{head} @{}", named.unwrap_or(""))
        })
        .collect()
}

#[test]
fn a_fix_runs_every_lint_pass_with_clippys_fix_then_formats_each_crate_in_turn() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    let fix = ["lint", "--fix", "--crate", "rust/a rust/b"];
    // `--fix` is a lint's alone, and parsed as the lint of the crates it names
    assert_eq!(
        parse(&words(&fix)),
        Some(("lint", words(&["rust/a", "rust/b"]), false))
    );
    assert_eq!(parse(&words(&["test", "--fix"])), None);
    let done = dispatch(&world, &words(&fix));
    assert_eq!(done.code, 0, "{}", done.stderr);
    let with = "--fix --allow-dirty --allow-staged";
    let each = |c: &str| {
        [
            format!("clippy --quiet --all-targets {with} @{c}"),
            format!("clippy --quiet --all-targets --all-features {with} @{c}"),
            format!("fmt @{c}"),
        ]
    };
    assert_eq!(asked(&world), [each("a"), each("b")].concat());
    assert!(done.stdout.contains(
        "rust-checks: lint --fix on rust/a: clippy's machine fixes applied, then formatted\n"
    ));
    assert!(done
        .stdout
        .contains("rust-checks: lint --fix ran on 2 crate(s)"));
}

#[test]
fn a_crate_clippy_cannot_fix_is_red_and_the_next_crate_is_still_fixed() {
    let (root, ..) = two_crates();
    let body = "case \"$*\" in clippy*/rust/a/*) echo 'error: could not compile' >&2; exit 101;; esac\nexit 0";
    let world = world_with(&root, body);
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains(
        "rust-checks: lint --fix FAILED on rust/a (clippy exit 101)\nerror: could not compile"
    ));
    // its first pass failed, so neither its second pass nor its format ran; the next crate's every pass did
    let a: Vec<String> = asked(&world)
        .into_iter()
        .filter(|c| c.ends_with("@a"))
        .collect();
    assert_eq!(a.len(), 1);
    assert_eq!(
        asked(&world).iter().filter(|c| c.ends_with("@b")).count(),
        3
    );
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/b:"));
}

#[test]
fn a_lint_held_back_is_allowed_in_every_fix_pass() {
    use crate::rustc::lint::fix::allowed;
    assert_eq!(allowed(&[]), Vec::<String>::new());
    assert_eq!(
        allowed(&["similar_names"]),
        words(&["-A", "clippy::similar_names"])
    );
}

#[test]
fn a_crate_whose_format_fails_after_its_fix_is_red_and_named() {
    let (root, ..) = two_crates();
    let body =
        "case \"$*\" in fmt*/rust/a/*) echo 'error: cannot parse' >&2; exit 1;; esac\nexit 0";
    let world = world_with(&root, body);
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains(
            "rust-checks: lint --fix FAILED on rust/a (format exit 1)\nerror: cannot parse"
        ),
        "{}",
        done.stderr
    );
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/b:"));
}
