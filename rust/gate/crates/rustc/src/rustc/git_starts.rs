// THE TESTS THAT START THE REAL GIT, COUNTED. A crate's test program tells a file of each `git` it starts, by the test that did
// (`karo_os::testkit::git::starting`), and more such tests in one module than the list says are too many: the rule was written down on
// 2026-12-16 with nothing to hold it, and ten days later one new module's 39 tests started 1,115 a run. The modules that stood over it when the
// count began are in `git_starts_standing.txt`, each with its own number, which goes down as they are mended and never up. The number
// of starts goes on the run's `test` line.
//
// WHO IS TOLD. A builder's own run of a crate that its change touches is red, for its builder can mend it. Promotion never is: two changes
// that add a test each are green alone and past the number together, and a module past it breaks nothing, yet on 2026-12-28 five such modules
// held 45 changes back. Promotion says the crate on a line of its output ([`SAID`] and a JSON record), and the runner files it as one task
// (`rust/gate/crates/lane_tier/src/snapshot/git_tests.rs`). Any other run says nothing.
//
// THE LIST IS MADE BY THIS COUNT: `make test-times CRATE="<dir> ..." GIT=1` runs each crate's tests whole, as promotion does, and prints
// its rows ([`rows`]). The first list was made otherwise, and left ten modules out.
//
// NOT SEEN: a `git` started past `karo_os` (a test's own `Command`, a script, a `make`), and one from a thread a test made, which is counted
// for the crate and for no test. A run of the tests that a hand names (`ONLY=`, `AGAIN=`) counts those alone. The coverage run counts nothing.
//
// A BUILDER'S RUN OF THE TESTS A CHANGE REACHES (`reaching.rs`) counts a module as a whole run does: where one of its tests started git and the
// module's others could take it past its number, those are run too, for their count alone ([`others`]). Counted by the reached tests alone, a
// module past its number was green for its builder and red in promotion, for every change beside it.
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::json;

use super::kept::test_targets;
use super::run::TESTS;
use super::{cargo_in, changed, crates, shown, side, start, Ran, World};
use crate::Reply;

// The variable that names the file, as `karo_os`'s test build reads it.
pub(super) const TO: &str = "KARO_GIT_STARTS";
// The make goals of a builder's own run.
const BUILDERS: [&str; 2] = ["builder-checks", "rust-test"];
// What opens promotion's line of a crate past its number; its JSON record follows.
const SAID: &str = "rust-checks: GIT TESTS ";
// The flag of `rust test-times` that asks for the list's rows.
pub(super) const FLAG: &str = "--git";
// The list, from the root of the tree whose tests are counted: a row a module, its crate, the module (`*`: every one of the crate) and how many
// tests it may hold. Its row `* * <n>` is the number of a module that no other row names, a GUESS (`docs/process/TESTS_DECIDE_ON_VALUES/why.md`).
//
// READ FROM THAT TREE, NEVER COMPILED IN: promotion runs `develop`'s build of this program. With the list inside it, a snapshot that mended the
// list was judged by the old one, and `develop` takes no red snapshot: on 2026-12-28 check-4460 and check-4462 were red so.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.limits_read_from_tree
pub(super) const LIST: &str = "rust/gate/crates/rustc/src/rustc/git_starts_standing.txt";

// The rows of the list in the tree `root`; none in a tree that has no such file, whose modules are held to no number.
fn standing(root: &Path) -> String {
    std::fs::read_to_string(root.join(LIST)).unwrap_or_default()
}

// How many tests of `module` of the crate `krate` may start it, by the rows of `standing`.
fn most(standing: &str, krate: &str, module: &str) -> usize {
    let rows = standing.lines().filter(|l| !l.starts_with('#'));
    let rows = rows.filter_map(|l| <[&str; 3]>::try_from(l.split(' ').collect::<Vec<_>>()).ok());
    let rows: Vec<[&str; 3]> = rows.collect();
    let own = |[c, m, _]: &&[&str; 3]| *c == krate && (*m == module || *m == "*");
    let any = |[c, m, _]: &&[&str; 3]| *c == "*" && *m == "*";
    let row = rows.iter().find(own).or_else(|| rows.iter().find(any));
    row.and_then(|[_, _, n]| n.parse().ok())
        .unwrap_or(usize::MAX)
}

// How many tests of each module `told` names, a line a start.
fn counted(told: &str) -> BTreeMap<&str, usize> {
    let tests: BTreeSet<&str> = told.lines().collect();
    let mut modules: BTreeMap<&str, usize> = BTreeMap::new();
    for (module, _) in tests.iter().filter_map(|t| t.rsplit_once("::")) {
        *modules.entry(module).or_default() += 1;
    }
    modules
}

// The tests of `krate` that a run of some of them left out and its count wants, by what it `told`, the lines of the tests that `ran` and the
// program's own list, `all`: those of each module within its number that could pass it with them.
fn left_out(standing: &str, krate: &str, told: &str, ran: &[String], all: &str) -> Vec<String> {
    let ran: BTreeSet<&str> = ran.iter().filter_map(|l| named(l)).collect();
    let all: Vec<&str> = all
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .collect();
    let mut wanted = Vec::new();
    for (module, n) in counted(told) {
        let own = |t: &&&str| t.rsplit_once("::").is_some_and(|(m, _)| m == module);
        let rest = all.iter().filter(own).filter(|t| !ran.contains(**t));
        let rest: Vec<String> = rest.map(|t| (*t).to_owned()).collect();
        let most = most(standing, krate, module);
        if n <= most && n + rest.len() > most {
            wanted.extend(rest);
        }
    }
    wanted
}

// The name of the test a line of a run's tells of, as the program lists it.
fn named(line: &str) -> Option<&str> {
    let (name, _) = line.strip_prefix("test ")?.split_once(" ... ")?;
    Some(name.strip_suffix(" - should panic").unwrap_or(name))
}

// After a green run of some of the tests of `krate`, whose lines are `ran`, the others that its count wants, run by `program`, which takes a
// test program's words and tells of its starts in the file `at` too. Only what they tell is kept: whether they pass is the whole run's to say.
pub(super) fn others(
    (root, krate): (&Path, &str),
    at: &Path,
    ran: &[String],
    program: &dyn Fn(&[String]) -> Ran,
) {
    let told = std::fs::read_to_string(at).unwrap_or_default();
    if told.is_empty() {
        return;
    }
    let all = program(&["--list".to_owned()]).stdout;
    let mut words = left_out(&standing(root), krate, &told, ran, &all);
    if !words.is_empty() {
        words.push("--exact".to_owned());
        program(&words);
    }
}

// A module past its number: its name, how many of its tests started it, and how many may.
type Past<'a> = (&'a str, usize, usize);

// The modules of `krate` with more tests than they may that started it, by the names `told`, a line a start.
fn over<'a>(standing: &str, krate: &str, told: &'a str) -> Vec<Past<'a>> {
    let all = counted(told).into_iter();
    let all = all.map(|(module, n)| (module, n, most(standing, krate, module)));
    all.filter(|(_, n, most)| n > most).collect()
}

// What a builder is told of a module past its number.
fn refusal(krate: &str, (module, n, most): &Past) -> String {
    format!("rust-checks: {krate}: {n} tests of `{module}` start the real git, {most} may\n  fix: hand the code \
        its values, or hold the repository in memory (`karo_gate_core::ci::fixtures::held_repo`, in a guard `karo_os::testkit::git::run`)\n")
}

// Whether the tree's change holds a file of the crate at `dir`: one whose nearest manifest is the crate's.
fn touched(root: &Path, dir: &str) -> bool {
    let of = |file: &String| {
        let mut above = Path::new(file).ancestors().skip(1);
        above.find(|d| root.join(d).join("Cargo.toml").is_file()) == Some(Path::new(dir))
    };
    let files = changed::files_since(root, &start::base_of(root));
    files.iter().any(of)
}

// How many starts the tests of the crate `manifest` told to the file `at`, and their run `ran` judged by who asked for it (the module's head).
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few
pub(super) fn judged(world: &World, manifest: &Path, at: &Path, ran: &mut Ran) -> usize {
    let told = std::fs::read_to_string(at).unwrap_or_default();
    let krate = shown(world, manifest);
    let over = over(&standing(&world.root), &krate, &told);
    if !over.is_empty() && super::again::asked(world) {
        // a run of some tests counts those alone, and the whole run has said the crate
        if world.only_of(manifest).is_empty() {
            let said = json!({"crate": krate, "modules": over});
            (world.at_once)(&format!("{SAID}{said}"));
        }
    } else if !over.is_empty()
        && BUILDERS.contains(&world.make.as_str())
        && touched(&world.root, &krate)
    {
        ran.code = if ran.code == 0 { 1 } else { ran.code };
        let said: String = over.iter().map(|past| refusal(&krate, past)).collect();
        ran.stderr.push_str(&said);
    }
    told.lines().count()
}

// `rust test-times --git --crate DIR...`: the list's rows of the crates `named`, each crate's tests run whole; exit 1 where a crate's did
// not build or pass, whose rows may be short.
pub(super) fn rows(world: &World, named: &[String]) -> Reply {
    let (mut stdout, mut stderr) = (String::new(), String::new());
    // the modules past the number of every module, whatever a row of theirs says
    let list = standing(&world.root);
    let any: Vec<&str> = list.lines().filter(|l| l.starts_with("* * ")).collect();
    let any = any.concat();
    for manifest in crates(&world.root, named) {
        let krate = shown(world, &manifest);
        let args = [
            "test",
            "--no-run",
            "--message-format=json",
            "--quiet",
            TESTS,
        ];
        let built = cargo_in(world, &args, &manifest, &[], None);
        let (ran, told) = if built.code == 0 {
            let exes = test_targets(&built.stdout);
            side::run_told(world, &side::Job::whole(&manifest, exes))
        } else {
            (built, String::new())
        };
        for (module, n, _) in over(&any, &krate, &told) {
            stdout.push_str(&format!("{krate} {module} {n}\n"));
        }
        if ran.code != 0 {
            let said = format!(
                "test-times: {krate} is not counted whole:\n{}{}\n",
                ran.stdout, ran.stderr
            );
            stderr.push_str(&said);
        }
    }
    let code = i32::from(!stderr.is_empty());
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
pub(super) mod tests;
