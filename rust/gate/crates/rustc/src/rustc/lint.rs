// THE LINT'S PASSES, each in the small lane (feature 451 T325, T355; 461 T258). Clippy with `-D warnings`, twice a crate - its default
// features and every feature - and a third time for a crate that names itself in its `[dev-dependencies]`.
//
// A PASS TOLD TO COMPILE ITS CRATE ALONE TAKES THE SMALL LANE (feature 451 T355), as a test build does (`kept/alone.rs`, feature
// 451 T347). Until then every pass took one of the two wide build slots whatever it compiled: with both held, the lint of
// `rust/gate/crates/reviews` after a body edit waited 55.5 and 49.9 s for 2.6 s of work. Measured 2026-11-27
// (`docs/records/measurements/2026-11-27/lint-memory/results.md`): a pass that compiles one crate alone is 0.08-0.37 GiB anonymous after a
// body edit and 0.66 GiB at the most (every source of the largest crate), one to three `clippy-driver` at once and no link - under
// the test build's 0.19-0.64 and 1.42 GiB that the lane was sized for, and in the lane in a test build's place, never beside one.
//
// ONE KEY A PASS, the test build's kind and never the test build's own. Measured the same day: after a dependency's body edit
// and a green test build, which kept ITS key, the lint compiled the dependency again (clippy's check units have their own
// fingerprints); and the `--lib` pass compiled the dependencies again straight after the `--all-targets` pass had (the crate's
// test-only feature off: other units). So a pass is told alone only by what that pass last built: its key is named by its words
// (`<crate>-lint--all-targets`, `...--all-features`, `...--lib`) and holds them with `-D warnings --no-deps`, beside what every such key
// holds - the dependencies' content ids (dev-dependencies too), the workspace's files (`clippy.toml` among them), the crate's
// manifest (its `[lints]`), the compiler - and the times. A pass told alone leaves its key as it is, red or green; a wide pass
// keeps its key where it passes, so a red wide pass and each pass after it are wide at the next lint too. A pool tree's pre-warm
// runs each pass of each crate it warms and keeps its key where it passes (`prewarm.rs`, feature 451 T411), so a builder's first
// lint after a handout is told alone.
//
// EVERY PASS TAKES THE LANE, TOLD ALONE OR NOT (461 T258). A pass told wide - its key moved, a red wide pass before it, a first
// lint in a target directory, outside a repository - took a wide slot, and lint held 125.7 of the 789.0 wide-held minutes in
// 2026-11-30 04:43Z-11:43Z (461 T259, 979c462f30; 628 holds, median 6.6 s, 90th 30.5, max 119.6) while a pass told wide after a `core` edit ran 1.2
// threads mean, 1 median, 3 at most, 2 `clippy-driver` at once and 0.30 GiB anonymous at most (461 T249,
// `docs/records/measurements/2026-11-30/build-slots/`, `holders.txt`, `runs.txt`): a slot whose builds burst to 22 cores held for one. So
// every pass takes the lane (`Told::lane_with`), and the telling now decides only whether its key is kept (and writes its
// `slot-tell` line, which still counts the passes told alone). Where the lane is held it takes a wide slot free at that instant,
// never a place in the wide queue (451 T425's overflow). A pass told wide compiles its changed dependencies too, under that
// lane's 1.42 GiB class by the one figure measured (0.30); a COLD pass (a target directory with no check units, which a pool
// tree's pre-warm fills first) was 0.38-0.58 GiB anonymous at the most, also under it (461 T261, 979c462f30,
// `docs/records/measurements/2026-11-30/lint-cold/results.md`) - what would move it out of the lane is a pass measured over 1.42 GiB.
//
// BUT ONE TOLD NOTHING IS LEFT TO COMPILE takes no slot and no token (497 T98), as a test build so told (489 T47): its key stands, as
// after a fix's joined passes (`lint/joined.rs`).
//
// Outside a repository no content id is read, so a key would hold no file and stand whatever moved: nothing is told there.
// A fresh run's lint (`FRESH=1`) is told like any other: cargo's fingerprints know nothing of it.
// Each telling writes a `slot-tell` line and each pass in the lane a `slot-small` line, as a test build's do; a lint's are told
// from a test build's by the span they lie in - the crate's `lint` line, where a test build's lie in its `build` line.
//
// VALIDATION'S LINT TAKES ONE WIDE SLOT (468 T225, [`wide`]): `rust lint --wide`, `make static`'s, runs every owed crate's passes
// side by side under one wide slot, each in a target directory of its own, once `L7R_LINT_WIDE` asks a width (none by default
// since 468 T256); every other lint keeps the lane, as above.
//
// A RED LINT NAMES ITS LINTS (feature 462 T580): the crate's `lint` line carries `lints`, each clippy lint the red pass named with
// its count ([`named`]), so a red is told mechanical (`similar_names`) from structural (`too_many_lines`, `type_complexity`) by its
// line and not by how long its fix took - on 2026-11-28 the builders' 96 red lint lines of 407 kept an exit code alone
// (`docs/records/measurements/2026-11-28/t579-lint-placement/results.md`).

use std::collections::BTreeMap;
use std::path::Path;

use super::{names_itself, phase, Kept, Ran, Told, World};

pub(super) mod fix;
mod joined;
pub(super) mod rewrite;
pub(super) mod wide;

// What every pass is told after `--`: warnings denied, and clippy's lints run over the crate alone (`--no-deps`, 468 T109).
//
// WHY THE CRATE ALONE: clippy lints every workspace crate it compiles, so a dependency's own denials (its `[lints.clippy]`
// `pedantic = deny`, or `-D warnings`) stopped each crate built on it before that crate was linted - lane-124's gate named ~40 crates
// 'could not compile' behind `l7r_shared`'s, and a seeded `needless_return` in one of them never showed. Observed 2026-12-03 on a
// scratch workspace, clippy 0.1.87: a crate with a `needless_return` over a dependency with a `doc_markdown` named the dependency's
// lint and exit 101; with `--no-deps` its own `needless_return`. The dependency compiles unlinted, and its lints are its own lint's
// to name (each crate of a gate is linted in its turn). `--no-deps` after `--` is clippy's as before it (cargo-clippy passes both to
// the driver); clippy's `--fix` implies it, so the fix passes (`fix.rs`) needed nothing.
pub(super) const STRICT: [&str; 3] = ["-D", "warnings", "--no-deps"];

// What clippy writes before a diagnostic's link to its lint's page, and what the link's lint follows.
const LINK: (&str, &str) = ("= help: for further information visit ", "/index.html#");

// The clippy lints a red pass's stderr names, each with the diagnostics it named it on (feature 462 T580): the lint of every
// `= help: for further information visit <clippy's pages>/index.html#<lint>` line, a name as clippy's pages spell it (`similar_names`,
// no `clippy::` before it).
//
// WHY THE RENDERED TEXT and not cargo's JSON: a pass asks for `json-render-diagnostics` (`phase::JSON`), under which cargo renders
// the diagnostics itself and its JSON holds none (observed 2026-11-28, method: a scratch crate with 12 denied diagnostics, clippy
// 0.1.87 - stdout one `build-finished` line, no `compiler-message`). Plain `json` holds each with its lint (`message.code.code`),
// but then the gate would have to render them for the builder in cargo's place and drop the copies itself (20 messages for the 12:
// `--all-targets` lints the lib twice) - what a builder reads would be the gate's wording of a red lint, for a count the link
// gives. The link is on every clippy diagnostic (all 10 of the 12, two lints twice), where the `-D clippy::<lint> implied by`
// note is on a lint's first alone.
//
// WHAT IT COSTS: a lint of the compiler's own (`unused_variables`, `dead_code`) and a compile error carry no link and are not
// named - the 2 of the 12 - so a red pass of those alone writes an empty list; and the names hang on clippy's wording of that
// line. The lints a fix-up is sized by are all clippy's.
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
// THE THIRD PASS (feature 451 T325): `--all-targets` reads `[dev-dependencies]`, so a crate that names itself there has its
// test-only feature on in both passes above, and its lines under that feature's `not(..)` - what the tools compile - would be
// linted by nothing. `--lib` reads no dev-dependency. Measured 2026-11-26 over the six such crates after a touch of `core` and
// `l7r_shared`: 7 check compiles and 12.8 s beside the two passes' 14 and 23.9 s
// (`docs/records/measurements/2026-11-26/feature-unify/lint-pass.sh`).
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

// What the lint of `manifest`'s crate runs, one line a pass with what every pass denies: held in its kept key (`verdict_key_with`,
// feature 470 T11), so a pass added, dropped or changed here runs every lint it reaches again. Before T11 the key held the crate's
// inputs alone, and after 451 T325 gave six crates a third pass `make builder-checks` answered 'lint unchanged' for each.
pub(super) fn words(manifest: &Path) -> String {
    passes(manifest)
        .iter()
        .map(|p| format!("{} -- {}\n", p.join(" "), STRICT.join(" ")))
        .collect::<Vec<_>>()
        .concat()
}

// The telling of one pass by its own key: named by its words, holding them with `-D warnings`. The pre-warm tells its passes by
// this too (`prewarm.rs`, feature 451 T411), so the key its passing pass keeps is the one the builder's lint is told by.
pub(super) fn told(world: &World, words: &[&str], manifest: &Path, kept: &Kept) -> Told {
    let name = format!("lint{}", words[2..].concat());
    let keyed = [words, &["--"], &STRICT].concat();
    Told::of(world, &name, manifest, kept, &keyed)
}

// One pass, in the small lane (461 T258), told by its own key (`inputs`: the run's content ids; none, or none read, is told wide), counted
// (feature 451 T528, `phase::counted`): cargo's JSON asked for after the pass's words, so its key, named by them, is unmoved.
fn pass(
    world: &World,
    words: &[&str],
    manifest: &Path,
    inputs: Option<&Kept>,
) -> (Ran, Option<usize>) {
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
) -> (Ran, Option<usize>) {
    let all = passes(manifest);
    let (mut ran, mut count) = pass(world, all[0], manifest, inputs);
    for words in &all[1..] {
        if ran.code != 0 {
            break;
        }
        let (next, more) = pass(world, words, manifest, inputs);
        (ran, count) = (next, count.zip(more).map(|(a, b)| a + b));
    }
    ran.stderr.push_str(&too_long(&ran));
    (ran, count)
}

// What a red pass that names a function too long adds (497 T37): how it is mended, which clippy's own words do not say, and the bar it
// then passes at. Empty for any other.
pub(super) fn too_long(ran: &Ran) -> String {
    let lower = super::fn_length::split::LOWER;
    let how = super::fn_length::split::HOW;
    named(&ran.stderr)
        .get("too_many_lines")
        .map_or_else(String::new, |n| {
            format!("rust-checks: too_many_lines: {n} function(s) too long: {how}. Once refused, it and each one split from it pass at {lower} lines or fewer (497 T37).\n")
        })
}
