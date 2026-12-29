// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.selected_by_change
// A CHANGED CRATE'S OWN TESTS THAT REACH ITS CHANGE: `make builder-checks`' tests, `karo-gate rust test --reaching --crate <dirs>`.
// Running every test of each changed crate cost over an hour of test time in a day of builders' checks, and a selection by reach was
// modeled to save over a quarter of it and to miss none of the 29 real reds whose tests were found
// (`docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-18/489-t70-own-crate-selection/results.md`).
//
// Each named crate runs its tests that reach what changed since the tree's own start, or since develop's merge base where the tree has
// none kept, and the tests it declares read the tree (`readers`). The reach is `kept/reach.rs`'s `own`. A crate none of whose
// tests is either is compiled, as no other step builds it.
//
// THE CRATE RUNS WHOLE where the scan of its sources cannot follow the change: a file of it that is no Rust source under `src/` (its
// manifest, `build.rs`, `tests/`, a data file), a workspace manifest, or a file it compiles in, whether of it or of a crate it builds
// from, but another crate's file that a `#[path]` makes a module of it, which is read as its own; a declared read moved where it names no readers; a test outside its library (`library_tests_only`); a changed line of any crate
// here that no rule names; or where every test is picked, so that its green is kept as the crate's.
//
// A CRATE WHOSE LAST GREEN STANDS IS NOT PICKED FOR (`kept/reached.rs`): that is asked of each before the scan, and where every crate's
// stands the run ends there, before any lock or slot.
//
// WHERE THE CHANGE IS OF COMMENTS ALONE NOTHING IS PICKED, BUILT OR TESTED (`comments.rs`), and the run ends before any lock or slot. In a
// light tree any other change is refused, as every step that compiles is (`light.rs`).
//
// WHAT IT MISSES is `kept/reach.rs`'s list - a trait's function the language calls (`Display::fmt`, `Drop::drop`), a re-export
// under another name - so a green here is no crate's green: the correctness tier runs each changed crate whole (`make rust-changed`) before develop moves. `make rust-test CRATE=` is the whole run by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::kept::{self, declared_readers, depended, rel_dir, Kept};
use super::only::first_three;
use super::start::base_of;
use super::{changed, comments, crates, light, named, phase, shown, start, Ran, Told, World};
use crate::Reply;

// The flag: a `test` run's alone.
pub(super) const FLAG: &str = "--reaching";

// THE CHECKS THAT COMPILE NOTHING RUN BESIDE THIS RUN'S READING: what a run reads before it asks for a build slot took as long as those
// checks did, one after the other. So `make builder-checks` starts both at once, and `--after <file>` names the pipe its checks answer
// on. The run picks its tests, then waits there, before it takes a lock or a slot: a red compiles nothing, and no slot is held for the
// wait. The checks' end says `go`, or `go again` where they wrote a file, which the file [`WROTE`] names lists, a line each. Where
// one is an input of a crate the run tests, as its test key reads them, or none is told, the tests are picked afresh over what stands now, and otherwise the pick stands: 45 of 175 runs read the tree twice for a
// list of a process decision, 3.8 s each and nothing beside it (2026-12-28).
// Anything else, a pipe closed by a killed run too, is no leave to go on.
const AFTER: &str = "--after";
// The variable that names the list of what they wrote. The list has a file of its own, since a build older than it takes any other words of
// the pipe for a red.
const WROTE: &str = "KARO_CHECKS_WROTE";
// The variable that hands this run the reading of the tree that the checks beside it go by, worded as `untracked::READ`'s: taken for the
// first pick and for the crates the change is of, and under a name of its own, since the tests it starts must see the disk as it is.
pub(super) const TREE: &str = "KARO_PICK_TREE";

// What the checks beside a run answered.
#[derive(Debug, PartialEq, Eq)]
enum Word {
    Go,
    Again,
    Stop,
}

// The checks' answer, waited for where `args` name a file to read it from; a run given none goes on.
fn word(args: &[String]) -> Word {
    let Some(at) = args.windows(2).find(|w| w[0] == AFTER) else {
        return Word::Go;
    };
    match std::fs::read_to_string(&at[1]).unwrap_or_default().trim() {
        "go" => Word::Go,
        "go again" => Word::Again,
        _ => Word::Stop,
    }
}

// The words of a crate's compile alone (`check`).
pub(super) const WORDS: [&str; 3] = ["check", "--all-targets", "--quiet"];

// One crate's check, its `Phase` line counting the crates it compiled, in the lane its telling gives (`kept/alone.rs`). After a joined
// build (`kept/joined.rs`) it has nothing left to compile. Where none was joined, the first crate after an edit compiles the edited one
// too and is wide, and each after it compiles itself alone and need not wait for a wide slot.
pub(super) fn compiled(world: &World, manifest: &Path, inputs: Option<&Kept>) -> Ran {
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = phase::opened(world, "check", &[manifest], began);
    let told = inputs
        .filter(|k| !k.git_dir.is_empty())
        .map_or_else(Told::wide, |k| {
            Told::of(world, "check", manifest, k, &WORDS)
        });
    let words = [&WORDS[..], &[phase::JSON]].concat();
    let ran = told.cargo(world, &words, manifest);
    if ran.code == 0 {
        super::kept::twice::say(world, "check", manifest, &ran.stdout);
    }
    let (done, count) = phase::counted(ran);
    phase::wrote_compiled(world, "check", &[manifest], (began, done.code), &count);
    done
}

// The crate directories the arguments name, each `--crate` value split on white space.
fn named_of(args: &[String]) -> Vec<String> {
    args.windows(2)
        .filter(|w| w[0] == "--crate")
        .flat_map(|w| w[1].split_whitespace())
        .map(str::to_owned)
        .collect()
}

// The run of the tests a change reaches, where `args` ask for one (`--reaching`). Each `--crate` word is resolved first, as any run's
// is. None for another run, or where a word names no crate, whose refusal is the run's own.
pub(super) fn routed(
    world: &World,
    cmd: &str,
    args: &[String],
    part: &dyn Fn(Vec<String>) -> World,
    then: &dyn Fn(&World, &[String]) -> Reply,
) -> Option<Reply> {
    if cmd != "test" || !args.iter().any(|a| a == FLAG) {
        return None;
    }
    let (args, said) = named::resolve(&world.root, args).ok()?;
    let mut reply = tested(world, &args, part, then);
    reply.stdout.insert_str(0, &said);
    Some(reply)
}

// What one named crate runs.
enum Pick {
    // Every test, and why.
    Whole(&'static str),
    // The filters of its picked tests, and how many tests they are, of how many.
    Part(Vec<String>, usize, usize),
    // None of its tests, of how many: its compile.
    Compiled(usize),
}

// The Rust files of `files` that another crate holds and `manifest`'s sources load as modules by a `#[path]`: its scan reads them as it
// does its own. The crate's sources are read only where one of `files` is among what they compile in.
fn loaded(
    root: &Path,
    inputs: &Kept,
    manifest: &Path,
    files: &BTreeSet<String>,
) -> BTreeSet<String> {
    let src = format!("{}src/", rel_dir(manifest, root));
    let own = |from: &str| from.starts_with(&src);
    let taken: BTreeSet<&String> = inputs
        .includes
        .iter()
        .filter(|(from, _)| own(from))
        .flat_map(|(_, files)| files)
        .filter(|f| files.contains(*f) && f.ends_with(".rs") && !own(f))
        .collect();
    if taken.is_empty() {
        return BTreeSet::new();
    }
    let modules = kept::module_files(root, manifest);
    taken
        .into_iter()
        .filter(|f| modules.contains(*f))
        .cloned()
        .collect()
}

// Does the delta `files` hold an input of `manifest`'s crate the scan cannot follow? Its declared reads count where `reads`; the files
// `followed`, which it loads from a crate whose change the scan starts from, do not.
fn beyond(
    root: &Path,
    inputs: &Kept,
    manifest: &Path,
    (files, shift): (&BTreeSet<String>, &changed::Shift),
    (reads, followed): (bool, &BTreeSet<String>),
) -> bool {
    let src = format!("{}src/", rel_dir(manifest, root));
    let rest: BTreeSet<String> = files
        .iter()
        .filter(|f| !(f.starts_with(&src) && f.ends_with(".rs") || followed.contains(*f)))
        .cloned()
        .collect();
    // a lint's own inputs are a test's but the declared reads (`changed::owns`)
    let cmd = if reads { "test" } else { "lint" };
    changed::owns(inputs, (root, cmd), manifest, (&rest, shift))
}

// The changed names, each crate's pick by its manifest, the lines of the crates left out since their last green stands, and the commit
// the change was taken from, where the run's green may be kept for it ([`as_read`]).
struct Picks {
    names: Vec<String>,
    each: Vec<(PathBuf, Pick)>,
    stood: String,
    base: Option<String>,
}

// Why there is no pick.
enum Unpicked {
    // Every crate runs whole, and why.
    Whole(String),
    // Nothing is built: the run's whole reply.
    Unbuilt(Reply),
}

// The reply that ends the run before a pick: the change since `base` is of comments alone, or the tree is a light one. With no commit the
// change is known to be from ([`start::of`]), it is never of comments alone.
fn unbuilt(root: &Path, base: &str, files: &BTreeSet<String>) -> Option<Reply> {
    let why = start::of(root).and_then(|_| comments::alone(root, base, files));
    let ends = why.map(|why| Reply {
        stdout: format!("{why}\n"),
        stderr: String::new(),
        code: 0,
    });
    ends.or_else(|| light::refusal(root, "test"))
}

// What the run read of the tree, and the changed names with each of `found`'s pick; `Err` says why there is none. The tree is looked
// at once for them all: the delta, the ids of its files and the changed lines each asked git of every file for themselves.
fn picked(world: &World, found: &[PathBuf]) -> (Option<Kept>, Result<Picks, Unpicked>) {
    let mut read = None;
    let picks = karo_base::untracked::held(|| picked_by(world, found, &mut read));
    (read, picks)
}

// Whether the files that `inputs` was read from stand as in the reading of the tree handed on ([`TREE`]), where there is one. The change is
// taken from that reading and the keys from the disk, so after an edit between the two a key holds code that no test was picked for.
fn as_read(root: &Path, inputs: &Kept) -> bool {
    let Some(tree) = karo_base::untracked::read_tree(root) else {
        return true;
    };
    let moved = karo_base::untracked::moved(root);
    let paths: Vec<&str> = moved.iter().map(String::as_str).collect();
    let args = [&["ls-tree", "-z", &tree, "--"][..], &paths].concat();
    let rows = kept::git_z(root, &args);
    let ids: BTreeMap<&str, &str> = rows
        .iter()
        .filter_map(|row| row.split_once('\t'))
        .filter_map(|(meta, path)| Some((path, meta.split(' ').nth(2)?)))
        .collect();
    let read = |p: &String| ids.get(p.as_str()).copied().unwrap_or_default();
    moved
        .iter()
        .all(|p| inputs.ids.get(p).is_some_and(|id| id == read(p)))
}

fn picked_by(world: &World, found: &[PathBuf], read: &mut Option<Kept>) -> Result<Picks, Unpicked> {
    let root: &Path = &world.root;
    let base = base_of(root);
    let (files, shift) = changed::delta(root, "test", &base)
        .map_err(|_| Unpicked::Whole("no commit to take the change from".to_owned()))?;
    if let Some(said) = unbuilt(root, &base, &files) {
        return Err(Unpicked::Unbuilt(said));
    }
    let inputs = &*read.insert(Kept::read(world, "test", kept::Reads::Tests, found));
    let mut stood = String::new();
    let (mut owed, mut standing) = (Vec::new(), Vec::new());
    for m in found {
        if let Some(line) = kept::reached::stands(world, m, &base, inputs) {
            stood.push_str(&line);
            standing.push(m);
        } else {
            owed.push(m.clone());
        }
    }
    if owed.is_empty() && !standing.is_empty() {
        return Err(Unpicked::Unbuilt(Reply {
            stdout: format!("{stood}rust-checks: no test picked, and nothing built: nothing that the {} crate(s) named read has moved since\n", found.len()),
            stderr: String::new(),
            code: 0,
        }));
    }
    let found = &owed[..];
    // a crate a named one builds from that the delta changed, in its own files or in one it loads, starts the closure too, named or not
    let mut starts = found.to_vec();
    // and one that stands whose changed file an owed one loads, or the scan could not follow that file
    let taken: BTreeSet<String> = found
        .iter()
        .flat_map(|m| loaded(root, inputs, m, &files))
        .collect();
    starts.extend(standing.into_iter().cloned().filter(|m| {
        let src = format!("{}src/", rel_dir(m, root));
        taken.iter().any(|f| f.starts_with(&src))
    }));
    for up in found.iter().flat_map(|m| depended(root, m, &inputs.all)) {
        let src = format!("{}src/", rel_dir(up, root));
        if !starts.contains(up)
            && (files.iter().any(|f| f.starts_with(&src))
                || !loaded(root, inputs, up, &files).is_empty())
        {
            starts.push(up.clone());
        }
    }
    let from: Vec<String> = starts
        .iter()
        .map(|m| format!("{}src/", rel_dir(m, root)))
        .collect();
    let unfollowed = |m: &Path, reads: bool| {
        let mut followed = loaded(root, inputs, m, &files);
        followed.retain(|f| from.iter().any(|src| f.starts_with(src)));
        beyond(root, inputs, m, (&files, &shift), (reads, &followed))
    };
    let (names, each) = kept::own_reached(root, &starts, &base).map_err(|at| {
        Unpicked::Whole(format!(
            "{at} changed outside every function and item, so what it reaches cannot be told"
        ))
    })?;
    let picks: Vec<Pick> = found
        .iter()
        .zip(each)
        .map(|(m, (_, tests))| {
            let readers = declared_readers(m);
            if !kept::library_tests_only(m) {
                return Pick::Whole("it holds tests outside its library's");
            }
            if unfollowed(m, readers.is_empty())
                || depended(root, m, &inputs.all)
                    .into_iter()
                    .any(|up| unfollowed(up, false))
            {
                return Pick::Whole("a file of it, or of a crate it builds from, that no test can be followed from changed");
            }
            let all = tests.len();
            let reached: Vec<String> = tests.iter().filter(|t| t.1).map(|t| t.0.clone()).collect();
            let runs = tests
                .iter()
                .filter(|(t, hit)| *hit || kept::reads_the_tree(&readers, t))
                .count();
            if runs == 0 {
                Pick::Compiled(all)
            } else if runs == all {
                Pick::Whole("every test of it reaches the change or reads the tree")
            } else {
                Pick::Part([reached, readers].concat(), runs, all)
            }
        })
        .collect();
    Ok(Picks {
        names,
        each: owed.into_iter().zip(picks).collect(),
        stood,
        base: as_read(root, inputs).then_some(base),
    })
}

// Whether the pick `first` of the crates `found` holds though the checks beside it wrote files since: they are named, and none is an input
// of one of the crates or of one it builds from, so that no key of theirs reads it. What the tests of a crate built from declare they
// read is in no key of the crates above it: read as theirs, a list of a process decision had the tests of most crates picked twice.
fn stands(
    world: &World,
    found: &[PathBuf],
    first: &(Option<Kept>, Result<Picks, Unpicked>),
) -> bool {
    let root: &Path = &world.root;
    let said = std::fs::read_to_string(world.root.var(WROTE)).unwrap_or_default();
    let wrote: BTreeSet<String> = said.lines().map(str::to_owned).collect();
    let Some(inputs) = first.0.as_ref().filter(|_| !wrote.is_empty()) else {
        return false;
    };
    let shift = changed::Shift::default();
    let reads = |cmd: &str, m: &Path| changed::owns(inputs, (root, cmd), m, (&wrote, &shift));
    !found.iter().any(|m| {
        reads("test", m)
            || depended(root, m, &inputs.all)
                .into_iter()
                .any(|up| reads("lint", up))
    })
}

// A `test --reaching` run: one run over every crate it tests, each with its own filters or none, the crates none of whose tests it runs
// compiled beside them, so that all they owe is built together and waited for once (`once.rs`). Where no crate has a test to run it is
// a `check` alone. `part` gives the run's world, `then` runs it.
fn tested(
    world: &World,
    args: &[String],
    part: &dyn Fn(Vec<String>) -> World,
    then: &dyn Fn(&World, &[String]) -> Reply,
) -> Reply {
    let found = crates(&world.root, &named_of(args));
    let run = |world: &World, cmd: &str, dirs: &[String]| {
        then(
            world,
            &[cmd.to_owned(), "--crate".to_owned(), dirs.join(" ")],
        )
    };
    let dirs: Vec<String> = found.iter().map(|m| shown(world, m)).collect();
    let pick = || phase::stretch(world, "reach-pick", &found, || picked(world, &found));
    let first = karo_base::untracked::given(&world.root.var(TREE), pick);
    let (read, got) = match word(args) {
        Word::Go => first,
        Word::Again if stands(world, &found, &first) => first,
        Word::Again => pick(),
        // the checks beside it said their reds
        Word::Stop => {
            return Reply {
                stdout: String::new(),
                stderr: String::new(),
                code: 1,
            }
        }
    };
    let world = World {
        read,
        ..part(Vec::new())
    };
    let Picks {
        names,
        each: picks,
        stood,
        base,
    } = match got {
        Ok(got) => got,
        Err(Unpicked::Unbuilt(said)) => return said,
        Err(Unpicked::Whole(why)) => {
            let mut whole = run(&world, "test", &dirs);
            whole.stdout.insert_str(
                0,
                &format!(
                    "rust-checks: test over the {} crate(s) named, whole (489 T80): {why}\n",
                    dirs.len()
                ),
            );
            return whole;
        }
    };
    let count = picks.len();
    let names = if names.is_empty() {
        "nothing a test can see".to_owned()
    } else {
        first_three(&names)
    };
    let mut stdout = format!("rust-checks: test over the {count} crate(s) named, their own tests reaching what changed since the tree's own start, else develop's merge base (489 T80, 490 T43): {names}\n{stood}");
    let (mut tests, mut beside) = (Vec::new(), Vec::new());
    let mut each = BTreeMap::new();
    let mut asked = Vec::new();
    for (manifest, pick) in picks {
        let dir = shown(&world, &manifest);
        asked.push((manifest.clone(), matches!(pick, Pick::Compiled(_))));
        let _ = match pick {
            Pick::Whole(why) => {
                each.insert(manifest, Vec::new());
                tests.push(dir.clone());
                writeln!(stdout, "rust-checks: test on {dir}: whole - {why}")
            }
            Pick::Part(filters, runs, all) => {
                let first = first_three(&filters);
                each.insert(manifest, filters);
                tests.push(dir.clone());
                writeln!(stdout, "rust-checks: test on {dir}: {runs} of {all} test(s) reach the change or read the tree - {first}")
            }
            Pick::Compiled(all) => {
                beside.push(dir.clone());
                writeln!(stdout, "rust-checks: test on {dir}: none of its {all} test(s) reaches the change, so it is compiled alone")
            }
        };
    }
    // with no crate to test, the others are the run's own and none stands beside them
    let (cmd, dirs, beside) = if tests.is_empty() {
        ("check", beside, Vec::new())
    } else {
        ("test", tests, beside)
    };
    let world = World {
        each,
        beside,
        ..world
    };
    let mut reply = run(&world, cmd, &dirs);
    if let Some(base) = base {
        kept::reached::keep(&world, &base, &asked);
    }
    reply.stdout.insert_str(0, &stdout);
    reply
}
