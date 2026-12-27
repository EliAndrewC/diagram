// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
// PROMOTION FILLS THE COMPILER CACHE (`shared.rs`). Its tests (`--own`) compile the crates a batch changed and what those are built on,
// but not every crate built on them, which each builder's tree then compiled for itself. So once the tests are green, and before
// `develop` moves, the other libraries are compiled too, a family at a time: `develop` never stands at a commit whose libraries are not in
// the cache. The GM, 2026-12-26: "having promotion take a little bit longer in order to have every builder be faster is a very good
// trade-off".
//
// THE BUILDERS' OWN COMPILE: a library as a crate's test build has it. `--examples`, of which no crate has one, makes cargo count the
// dev-dependencies' features (`testkit`), as a test build does and a plain build does not; and no test program is compiled.
//
// AFTER THE TESTS: a red batch moves nothing, so nothing is filled for it. A library that does not compile here is no red: the tests
// passed, and the builder who needs it compiles it.
//
// ITS COUNT, on its `Phase` line ([`STEP`]): `libraries`, the commit's own, and `standing`, those of them that went into the cache as they
// were compiled, now or before. [`BOOK`] keeps each one's file and time in the target directory; a library compiled again past the cache
// has another time and so stands no longer.
//
// A NOTE OF EACH THAT STANDS, for the builders' trees (`given_back.rs`): by it a tree gives up a copy of its own of a library the cache has.
//
// ONE THE CACHE MAY HAVE DROPPED IS ASKED FOR AGAIN (S2045; `asked` on the line). The book says what went in and not what is still there, and a
// library nobody asked for since is dropped in time (42 h at 20 GiB, by the mean hour). The cache cannot be asked for a crate by name; a compile is the
// question. So the file of each library as old as the cache's oldest entry is taken away, and cargo makes it again: served where it
// stands, which counts as a read and keeps it, or compiled and stored where it is gone.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::run::{cargo_call, run_in};
use super::{cover, crates, family, map_work, phase, slot, World};

pub(super) const STEP: &str = "shared-fill";
pub(super) const BOOK: &str = "shared-fill.json";

// The families' libraries compiled into the cache after a green `--own` run of promotion's tree, and the line that says so; nothing for
// any other run.
pub(super) fn filled(world: &World) -> String {
    let Some(since) = world.own.as_ref().and_then(|_| world.shared.filling()) else {
        return String::new();
    };
    let (all, _) = map_work::kept(&world.root, crates(&world.root, &[]));
    let mut all: Vec<(PathBuf, PathBuf)> = all
        .into_iter()
        .filter(|m| m.with_file_name("src").join("lib.rs").is_file())
        .map(|m| (family(&m), m))
        .collect();
    all.sort();
    let book = world.target.join(BOOK);
    let text = std::fs::read_to_string(&book).unwrap_or_default();
    let had: BTreeMap<String, String> = serde_json::from_str(&text).unwrap_or_default();
    let edge = world.shared.edge();
    let asked = edge.map_or(0, |edge| asked_again(&had, edge));
    let (mut libraries, mut red) = (BTreeMap::new(), 0);
    for group in all.chunk_by(|a, b| a.0 == b.0) {
        let group: Vec<&Path> = group.iter().map(|(_, m)| m.as_path()).collect();
        let (code, built) = family_filled(world, &group);
        red += usize::from(code != 0);
        libraries.extend(built);
    }
    let count = libraries.len();
    let since_then = stamp(since);
    libraries.retain(|at, time| had.get(at) == Some(time) || *time >= since_then);
    let _ = std::fs::write(&book, json!(libraries).to_string());
    if let Some(edge) = edge {
        world.shared.noted(world, libraries.keys(), edge);
    }
    let standing = libraries.len();
    let fields = [
        ("libraries", count),
        ("standing", standing),
        ("asked", asked),
    ];
    let fields = fields.map(|(k, n)| (k.to_owned(), json!(n)));
    let ran = (since, i32::from(red > 0));
    phase::wrote_with(world, STEP, ran, fields.into_iter().collect());
    let short = match red {
        0 => String::new(),
        n => format!("; {n} of the crates' families did not compile whole, which fails nothing"),
    };
    format!("rust-checks: {standing} of the {count} libraries stand in the compiler cache{short}\n")
}

// The libraries of the book `had` made before `edge` and not again since taken away, so that cargo makes them again: how many.
fn asked_again(had: &BTreeMap<String, String>, edge: SystemTime) -> usize {
    let edge = stamp(edge);
    let old = had.iter().filter(|(at, time)| {
        **time < edge && made(at).as_ref() == Some(time) && std::fs::remove_file(at).is_ok()
    });
    old.count()
}

// The time of the library's file `at`, as the book holds it.
fn made(at: &str) -> Option<String> {
    let time = std::fs::metadata(at).and_then(|m| m.modified()).ok()?;
    Some(stamp(time))
}

// One family's libraries built in one cargo call, its `build` line naming its crates: cargo's exit, and each library's file with its time.
fn family_filled(world: &World, group: &[&Path]) -> (i32, BTreeMap<String, String>) {
    let names: Vec<String> = group
        .iter()
        .filter_map(|m| cover::package_name(m))
        .collect();
    let mut args = vec!["build", "--lib", "--examples", "--keep-going", "--quiet"];
    args.push(phase::JSON);
    args.extend(names.iter().flat_map(|n| ["-p", n]));
    let (words, mut env) = cargo_call(world, &args, group[0], &[], None);
    let slot = slot::around_as(world, "build", group, &words, &mut env);
    world.shared.wrap(world, &words, &mut env);
    let began = SystemTime::now();
    let ran = run_in(Some(&world.root), &world.cargo, &words, &env);
    drop(slot);
    let count = phase::Compiled::of(&ran);
    phase::wrote_compiled(world, "build", group, (began, ran.code), &count);
    (ran.code, libraries(&ran.stdout))
}

// The workspace's own libraries cargo's messages name, each by its file and that file's time.
fn libraries(stdout: &str) -> BTreeMap<String, String> {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["target"]["kind"][0] == "lib" && ours(&v["package_id"]))
        .filter_map(|v| {
            let at = v["filenames"][0].as_str()?.to_owned();
            let time = made(&at)?;
            Some((at, time))
        })
        .collect()
}

// Whether cargo's id of a package names one of this tree.
fn ours(id: &Value) -> bool {
    id.as_str().is_some_and(|id| id.starts_with("path+"))
}

// A time as the book holds it: its nanoseconds, in a width that sorts as the times do.
fn stamp(at: SystemTime) -> String {
    let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    format!("{:020}", since.as_nanos())
}
