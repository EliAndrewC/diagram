// THE LINT'S PASSES, each in the small lane. Clippy with `-D warnings`, twice a crate - its default features and every feature - and a
// third time for a crate that names itself in its `[dev-dependencies]`.
//
// EVERY PASS TAKES THE SMALL LANE and queues for none of the wide build slots (`Told::lane_with`), as a test build of one crate does
// (`kept/alone.rs`). A pass is too small to hold a wide slot: one that compiles its crate alone took 0.66 GiB at the most, one that
// compiled its changed dependencies too ran about one thread and 0.30 GiB, and a cold one (no check units in the target directory) ran
// 11 or 12 compilers at once but took 0.58 GiB, all under the 1.42 GiB the lane is sized for. A pass measured over that would have to
// leave the lane. Where the lane is held, a pass takes a wide slot free at that instant, never a place in the wide queue. The
// measurements: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-27/lint-memory/results.md`,
// `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-30/build-slots/results.md` and `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-30/lint-cold/results.md`.
//
// ONE KEY A PASS, of the test build's kind and never the test build's own, says whether the pass compiles its crate alone. Clippy's
// check units have their own fingerprints, so the lint compiles a changed dependency again after a test build has; and the `--lib`
// pass compiles the dependencies again after the `--all-targets` pass, the crate's test-only feature being off. So a pass is told alone
// only by what the same pass last built, for this crate or another of its family. Its key is named by its words
// (`<crate>-lint--all-targets`, `...--all-features`, `...--lib`) and holds them with `-D warnings --no-deps`, beside what every such key
// holds: the crate's own sources and manifest (its `[lints]`), its dependencies' (dev-dependencies too), the workspace's files
// (`clippy.toml` among them), the compiler and the times. A pass that compiles and passes keeps its key, told alone or wide; a red one
// leaves the kept key as it was, so a red wide pass, and each pass after it, which is not run, are wide at the next lint too.
// Told alone or wide, a pass takes the lane, and its `slot-tell` line says which; only one told nothing is left to compile takes none.
//
// A PASS TOLD NOTHING IS LEFT TO COMPILE takes no slot and no token, as a test build so told: its key stands, as after a fix's joined
// passes (`lint/joined.rs`).
//
// Outside a repository no content id is read, so a key would hold no file and stand whatever moved: nothing is told there.
// A fresh run's lint (`FRESH=1`) is told like any other: cargo's fingerprints know nothing of it.
// Each telling writes a `slot-tell` line and each pass in the lane a `slot-small` line, as a test build's do; a lint's are told
// from a test build's by the span they lie in - the crate's `lint` line, where a test build's lie in its `build` line.
//
// ON THE CRITICAL PATH, where the lane's validation runs, no pass takes the lane: it takes a critical build's place, and the run keeps
// that one from its first pass to its last (`once.rs`'s `lints`, `slot/stay.rs`). Given back at each pass it was waited for again: over
// 2026-12-18 to 12-22 the landing's lint stood 368 such waits after the coverage beside it had ended, 35% of its seconds there
// (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/standalone-s1781-joined-strict-lint/results.md`). An ordinary run gives its lane place back at
// each pass, since the lane is two wide and other trees' short builds stand in it.
//
// ONE CALL FOR A WHOLE FAMILY, as `lint --fix` makes, was tried there and turned down (the same page): under one held place it was no
// faster than a crate at a time, and it was slower where most crates are red.
//
// VALIDATION'S LINT CAN TAKE ONE WIDE SLOT ([`wide`]): `rust lint --wide`, `make static`'s, runs every owed crate's passes under one
// wide slot, as many at once as `KARO_LINT_WIDE` asks (none by default), each place with a target directory of its own; every other lint
// keeps the lane, as above.
//
// A RED LINT NAMES ITS LINTS: the crate's `lint` line carries `lints`, each clippy lint the red pass named with its count ([`named`]),
// so a mechanical red (`similar_names`) is told from a structural one (`too_many_lines`, `type_complexity`) by its line and not by how
// long its fix took.

use std::collections::BTreeMap;
use std::path::Path;

use super::{names_itself, phase, Kept, Ran, Told, World};

pub(super) mod fix;
mod joined;
pub(super) mod rewrite;
pub(super) mod undo;
pub(super) mod wide;

// What every pass is told after `--`: warnings denied, and clippy's lints run over the crate alone (`--no-deps`).
//
// WHY THE CRATE ALONE: clippy lints every workspace crate it compiles, so without `--no-deps` a dependency's own denials (its
// `[lints.clippy]` `pedantic = deny`, or `-D warnings`) stop each crate built on it before that crate is linted, and the crate's own
// faults stay hidden behind the dependency's. With it the dependency compiles unlinted, and its lints are its own lint's to name (each
// crate of a gate is linted in its turn). `--no-deps` means the same after `--` as before it (cargo-clippy passes both to the driver);
// clippy's `--fix` implies it, so the fix passes (`fix.rs`) do not name it.
pub(super) const STRICT: [&str; 3] = ["-D", "warnings", "--no-deps"];

// What clippy writes before a diagnostic's link to its lint's page, and what the link's lint follows.
const LINK: (&str, &str) = ("= help: for further information visit ", "/index.html#");

// The clippy lints a red pass's stderr names, each with the number of diagnostics it named it on: the lint of every
// `= help: for further information visit <clippy's pages>/index.html#<lint>` line, a name as clippy's pages spell it (`similar_names`,
// no `clippy::` before it).
//
// WHY THE RENDERED TEXT and not cargo's JSON: a pass asks for `json-render-diagnostics` (`phase::JSON`), under which cargo renders
// the diagnostics itself and its JSON holds none. Plain `json` holds each with its lint (`message.code.code`), but then the gate would
// have to render them for the builder in cargo's place and drop the copies itself (`--all-targets` lints the lib twice): what a
// builder reads would be the gate's wording of a red lint, for a count the link gives. The link is on every clippy diagnostic, where
// the `-D clippy::<lint> implied by` note is on a lint's first alone.
//
// WHAT IT COSTS: a lint of the compiler's own (`unused_variables`, `dead_code`) and a compile error carry no link and are not
// named, so a red pass of those alone writes an empty list; and the names hang on clippy's wording of that line.
pub(super) fn named(stderr: &str) -> BTreeMap<String, usize> {
    let mut lints = BTreeMap::new();
    for lint in stderr
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix(LINK.0))
        .filter_map(|url| url.rsplit_once(LINK.1))
        .map(|(_, lint)| lint.trim())
        .filter(|lint| !lint.is_empty())
    {
        *lints.entry(lint.to_owned()).or_insert(0) += 1;
    }
    lints
}

// The clippy calls of `manifest`'s crate, in order.
//
// THE THIRD PASS: `--all-targets` reads `[dev-dependencies]`, so a crate that names itself there has its test-only feature on in both
// passes above, and its lines under that feature's `not(..)` - what the tools compile - would be linted by nothing. `--lib` reads no
// dev-dependency.
pub(super) fn passes(manifest: &Path) -> Vec<&'static [&'static str]> {
    let mut passes: Vec<&[&str]> = vec![
        &["clippy", "--quiet", "--all-targets"],
        &["clippy", "--quiet", "--all-targets", "--all-features"],
    ];
    if names_itself(manifest) {
        passes.push(&["clippy", "--quiet", "--lib"]);
    }
    passes
}

// What the lint of `manifest`'s crate runs, one line a pass with what every pass denies. The crate's kept key holds it
// (`verdict_key_with`), so a pass added, dropped or changed here runs every lint it reaches again; without it a kept green lint would
// stand over a pass that never ran.
pub(super) fn words(manifest: &Path) -> String {
    passes(manifest)
        .iter()
        .map(|p| format!("{} -- {}\n", p.join(" "), STRICT.join(" ")))
        .collect::<Vec<_>>()
        .concat()
}

// The telling of one pass by its own key: named by its words, holding them with [`STRICT`].
pub(super) fn told(world: &World, words: &[&str], manifest: &Path, kept: &Kept) -> Told {
    let name = format!("lint{}", words[2..].concat());
    let keyed = [words, &["--"], &STRICT].concat();
    Told::of(world, &name, manifest, kept, &keyed)
}

// One pass, in the small lane, told by its own key (`inputs`: the run's content ids; where there are none, or none was read, the pass is
// told wide), its compiles counted (`phase::counted`). The flag that asks cargo for JSON is added after the key is made from the pass's
// words, so it does not change the key.
fn pass(
    world: &World,
    words: &[&str],
    manifest: &Path,
    inputs: Option<&Kept>,
) -> (Ran, phase::Compiled) {
    let told = inputs
        .filter(|k| !k.git_dir.is_empty())
        .map_or_else(Told::wide, |k| told(world, words, manifest, k));
    let counted = [words, &[phase::JSON]].concat();
    phase::counted(told.lane_with(world, &counted, manifest, &STRICT))
}

// The lint of `manifest`'s crate: a pass that fails is the answer, and no later pass runs. Its count is the passes' crates compiled
// summed, none where a pass gave none.
pub(super) fn linted(
    world: &World,
    manifest: &Path,
    inputs: Option<&Kept>,
) -> (Ran, phase::Compiled) {
    let all = passes(manifest);
    let (mut ran, mut count) = pass(world, all[0], manifest, inputs);
    for words in &all[1..] {
        if ran.code != 0 {
            break;
        }
        let (next, more) = pass(world, words, manifest, inputs);
        (ran, count) = (next, count.and(more));
    }
    ran.stderr.push_str(&too_long(&ran));
    (ran, count)
}

// What a red pass that names a function too long adds: how it is mended, which clippy's own words do not say, and the bar it then
// passes at. Empty for any other.
// PROCESS: FUNCTION_SPLIT_BY_STEPS.split_by_steps
pub(super) fn too_long(ran: &Ran) -> String {
    let lower = super::fn_length::split::LOWER;
    let how = super::fn_length::split::HOW;
    named(&ran.stderr)
        .get("too_many_lines")
        .map_or_else(String::new, |n| {
            format!("rust-checks: too_many_lines: {n} function(s) too long: {how}. Once refused, it and each one split from it pass at {lower} lines or fewer, or under `// ONE STEP: <reason>` directly above it where it is truly one step (497 T37).\n")
        })
}
