// Tests of the programs a project lists, on real ones: what is judged here is whether each was started. The projects are made up.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use l7r_project::listed::Listed;

use super::{by_name, each, handed, named, start, start_in_hook, told, told_in_hook, told_within};
use super::{project_place, LAUNCHER};
use crate::tempdir::TempDir;

fn project(name: &str, checks: &str) -> TempDir {
    let dir = TempDir::new(name);
    let file = dir.path().join(l7r_project::listed::file("checks"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, checks).unwrap();
    dir
}

fn script(top: &Path, name: &str, text: &str) {
    std::fs::write(top.join(name), text).unwrap();
}

// Catches a program that was not given its input, or not started at the tree's top, and a refusal lost.
#[test]
fn each_is_given_the_input_and_its_answer_read() {
    let dir = project("listed-each", "echo = \"cat\"\nno = \"sh no.sh\"\n");
    script(dir.path(), "no.sh", "echo refused >&2\nexit 2\n");
    let said = each(dir.path(), "checks", "a.rs\nb.rs\n").unwrap();
    let said: Vec<_> = said
        .into_iter()
        .map(|(l, s)| (l.name, s.unwrap()))
        .collect();
    assert_eq!(
        (said[0].0.as_str(), said[0].1.out.as_str()),
        ("echo", "a.rs\nb.rs")
    );
    let no = &said[1].1;
    assert_eq!((no.code, no.err.as_str()), (2, "refused"));
}

// Catches a failed program's words taken as its answer, by a caller that knows no exit but 0.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn what_one_prints_is_told_and_any_other_exit_is_an_error() {
    let dir = project("listed-told", "echo = \"cat\"\nno = \"sh no.sh\"\n");
    script(dir.path(), "no.sh", "echo half\necho broke >&2\nexit 2\n");
    let asked = |name| told(dir.path(), ("checks", name), "a.rs\n");
    assert_eq!(asked("echo"), Ok(Some("a.rs".to_owned())));
    assert_eq!(asked("none"), Ok(None));
    let why = asked("no").unwrap_err();
    assert!(why.ends_with("failed: broke"), "{why}");
    let in_hook = told_in_hook(dir.path(), ("checks", "echo"), "a.rs\n");
    assert_eq!(in_hook, Ok(Some("a.rs".to_owned())));
}

// Catches a program that hangs holding its asker for good, and the environment it is started with lost on the way.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_that_gives_no_answer_in_its_time_is_ended_and_said() {
    let dir = project("listed-within", "echo = \"cat\"\nhangs = \"sleep 600\"\n");
    let asked = |name, limit| told_within(dir.path(), ("checks", name), "a.rs\n", limit);
    assert_eq!(asked("echo", 60), Ok(Some("a.rs".to_owned())));
    let why = asked("hangs", 1).unwrap_err();
    let held = why.ends_with("it gave no answer in 1 s and was ended");
    assert!(held, "{why}");
    let bare = project("listed-within-none", "");
    std::fs::remove_file(bare.path().join(l7r_project::listed::file("checks"))).unwrap();
    assert_eq!(
        told_within(bare.path(), ("checks", "echo"), "", 60),
        Ok(None)
    );
    let mut one = std::process::Command::new("sh");
    one.args(["-c", "echo $A${B-none}"])
        .env("A", "a")
        .env_remove("B");
    let mut bounded = super::ended_after(&one, 60);
    // given before the program's own, which takes it off
    assert!(bounded.get_envs().any(|(k, v)| k == "B" && v.is_none()));
    let said = bounded.output().unwrap();
    assert_eq!(String::from_utf8_lossy(&said.stdout), "anone\n");
}

// Catches a program that never ran taken as one that passed, and those after it left unasked.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_that_cannot_be_started_is_said_and_the_rest_are_asked() {
    let lines = "gone = \"tools/gone\"\nlost = \"sh lost.sh\"\nunbuilt = \"sh unbuilt.sh\"\n\
                 cut = \"sh cut.sh\"\nlast = \"true\"\n";
    let dir = project("listed-gone", lines);
    script(dir.path(), "lost.sh", "tools/none\n");
    script(dir.path(), "unbuilt.sh", "exit 75\n");
    // the shell's own pid, and no other
    script(dir.path(), "cut.sh", "kill -KILL $$\n");
    let said = each(dir.path(), "checks", "").unwrap();
    let why = |n: usize| said[n].1.as_ref().unwrap_err().as_str();
    let list = dir.path().join(".settings/project/checks.toml");
    let opening = format!(
        "the project's `gone` (`tools/gone`, in {}) failed: it could not be started: ",
        list.display()
    );
    assert!(why(0).starts_with(&opening), "{}", why(0));
    assert!(why(1).contains("it could not be started: exit 127: "));
    assert!(why(2).contains("it could not be started: exit 75: "));
    assert!(why(3).ends_with("a signal ended it before it answered"));
    assert!(said[4].1.as_ref().unwrap().ok());
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_that_cannot_be_read_starts_nothing() {
    let dir = project("listed-broken", "<<<<<<< ours\n");
    assert!(each(dir.path(), "checks", "").is_err());
}

// Catches a caller's word of several parted at its spaces, and another program of the list started.
#[test]
fn one_asked_by_name_is_given_the_callers_words_whole() {
    let dir = project("listed-named", "no = \"false\"\necho = \"sh said.sh a\"\n");
    script(dir.path(), "said.sh", "printf '%s|' \"$@\"\n");
    let words = ["b c".to_owned(), String::new()];
    let said = named(dir.path(), ("checks", "echo"), &words)
        .unwrap()
        .unwrap();
    assert_eq!(said.out, "a|b c||");
    assert_eq!(named(dir.path(), ("checks", "other"), &[]), Ok(None));
}

// Catches a report whose program is not built taken for its answer.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_asked_by_name_and_not_built_is_an_error() {
    let dir = project("listed-named-unbuilt", "gone = \"sh gone.sh\"\n");
    script(dir.path(), "gone.sh", "echo none kept >&2; exit 75\n");
    let why = named(dir.path(), ("checks", "gone"), &[]).unwrap_err();
    assert!(why.contains("exit 75: none kept"), "{why}");
}

// Catches the wrong program of a list asked, its words or input dropped, or one not built taken as an answer.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_is_asked_by_its_name_with_words_and_input() {
    let lines = "no = \"false\"\nyes = \"sh yes.sh\"\nunbuilt = \"sh unbuilt.sh\"\n";
    let dir = project("listed-name", lines);
    script(dir.path(), "yes.sh", "echo \"$1\"; cat; exit 2\n");
    script(dir.path(), "unbuilt.sh", "exit 75\n");
    let top = dir.path();
    let ask = |name: &str| by_name((top, top), ("checks", name), &["word"], "in");
    let said = ask("yes").unwrap().unwrap();
    assert_eq!((said.code, said.out.as_str()), (2, "word\nin"));
    assert!(ask("other").unwrap().is_none());
    assert!(ask("unbuilt").unwrap_err().contains("exit 75"));
}

// A project whose list starts `rust/shop/two_words` by a launcher that says how it was asked, and the tools' directory beside it with that
// program kept, which says what it was started with.
fn shop(name: &str) -> (TempDir, Listed) {
    let d = project(name, "");
    let top = d.path();
    let put = |rel: &str, text: &str| {
        let at = top.join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, text).unwrap();
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    std::fs::create_dir(top.join(".git")).unwrap();
    let launcher = "scripts/gates/l7r-gate.sh";
    put(
        launcher,
        "#!/bin/sh\necho \"launcher [$L7R_GATE_HOOK] $*\"\n",
    );
    let says = |at: &str| {
        let env = "[$L7R_GATE_HOOK] $L7R_GATE_NO_BUILD $L7R_GATE_BUILD ${L7R_GATE_TREE##*/} ${L7R_GATE_STARTED##*/}";
        format!("#!/bin/sh\necho \"{at} {env} $* $(cat)\"\n")
    };
    for at in ["l7r-shop-two-words", "running.l7r-shop-two-words"] {
        put(&format!("tools/side/{at}/l7r-shop-two-words"), &says(at));
        put(
            &format!("tools/side/{at}/l7r-shop-two-words.build.json"),
            "id\n",
        );
        put(&format!("tools/side/{at}/clone"), &top.to_string_lossy());
    }
    put("tools/on", &format!("{}\n", top.display()));
    l7r_text::env::set("L7R_TOOLS_DIR", top.join("tools"));
    let listed = Listed {
        name: "Stop".to_owned(),
        command: format!("{launcher} project rust/shop/two_words judge a"),
        list: top.join("guards.toml"),
        top: top.to_path_buf(),
    };
    (d, listed)
}

fn hooked(d: &TempDir, listed: &Listed) -> String {
    start_in_hook(d.path(), listed, "in").unwrap().out
}

// Catches a listed guard that pays the launcher at every tool call, and one started otherwise than the launcher starts it.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_kept_program_is_started_itself_the_running_build_s_first() {
    let (d, listed) = shop("listed-kept");
    let top = d.path().file_name().unwrap().to_string_lossy().into_owned();
    let said = |at: &str| format!("{at} [] 1 id {top} l7r-shop-two-words judge a in");
    assert_eq!(hooked(&d, &listed), said("l7r-shop-two-words"));
    std::fs::create_dir(d.path().join("tools/running")).unwrap();
    std::fs::write(d.path().join("tools/running/commit"), "0\n").unwrap();
    assert_eq!(hooked(&d, &listed), said("running.l7r-shop-two-words"));
}

// Catches a hook that compiles or waits where no program is kept for this repository, and a kept one of another repository started.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
#[test]
fn with_none_kept_the_launcher_is_asked_as_by_a_hook() {
    let (d, listed) = shop("listed-unkept");
    let query = "launcher [1] project rust/shop/two_words judge a";
    let other = TempDir::new("listed-other");
    std::fs::create_dir(other.path().join(".git")).unwrap();
    let tools = d.path().join("tools");
    std::fs::write(tools.join("on"), other.path().to_string_lossy().as_ref()).unwrap();
    assert_eq!(hooked(&d, &listed), query, "kept for another repository");
    std::fs::write(tools.join("on"), d.path().to_string_lossy().as_ref()).unwrap();
    std::fs::remove_file(tools.join("side/l7r-shop-two-words/l7r-shop-two-words")).unwrap();
    assert_eq!(hooked(&d, &listed), query, "none kept");
    // the real tools' directory, which keeps no such program, and a fixture's own target
    l7r_text::env::unset("L7R_TOOLS_DIR");
    l7r_text::env::set("HOME", d.path());
    assert_eq!(hooked(&d, &listed), query);
    l7r_text::env::set("L7R_GATE_TARGET", d.path());
    assert_eq!(hooked(&d, &listed), query);
}

// Catches a project with no scripts of ours whose lists start a launcher that is not there, and one of its programs asked through the
// launcher, or another repository's started, where its own is kept.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_project_without_the_launcher_is_served_by_the_running_build() {
    let (d, mut listed) = shop("listed-elsewhere");
    let tools = d.path().join("tools");
    let other = TempDir::new("listed-project");
    std::fs::create_dir(other.path().join(".git")).unwrap();
    listed.top = other.path().to_path_buf();
    std::fs::create_dir_all(tools.join("good/scripts/gates")).unwrap();
    let running = tools.join("good").join(LAUNCHER);
    let says = "#!/bin/sh\necho \"running [$L7R_GATE_HOOK] $L7R_PROJECT_TREE $*\"\n";
    std::fs::write(&running, says).unwrap();
    std::fs::set_permissions(&running, std::fs::Permissions::from_mode(0o755)).unwrap();
    let of = |hook: &str| {
        let top = other.path().display();
        format!("running [{hook}] {top} project rust/shop/two_words judge a")
    };
    assert_eq!(hooked(&d, &listed), of("1"), "none kept");
    assert_eq!(start(other.path(), &listed, "").unwrap().out, of(""));
    let place = project_place(&tools, other.path()).unwrap();
    let main = other.path().canonicalize().unwrap();
    let name = main.to_string_lossy()[1..].replace('/', "+");
    assert_eq!(place, tools.join("projects").join(name));
    let kept = place.join("l7r-shop-two-words");
    std::fs::create_dir_all(place.parent().unwrap()).unwrap();
    std::fs::create_dir(&place).unwrap();
    std::fs::rename(tools.join("side/l7r-shop-two-words"), kept).unwrap();
    assert!(hooked(&d, &listed).starts_with("l7r-shop-two-words [] 1 id"));
}

// Catches a suite that judges develop's kept program in place of the one its tree changes.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.suite_waits_no_compile.
#[test]
fn a_suite_s_call_goes_to_the_launcher_as_a_typed_one() {
    let (d, listed) = shop("listed-suite");
    l7r_text::env::set("L7R_LISTED_SUITE", "1");
    assert_eq!(
        hooked(&d, &listed),
        "launcher [] project rust/shop/two_words judge a"
    );
}

// Catches an older build's usage, its answer to a verb it has no arm for, taken as the project's refusal; and a refusal of its own, or
// another program's usage, taken for one.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_build_that_does_not_know_the_words_gave_no_answer() {
    let (d, mut listed) = shop("listed-usage");
    let launcher = d.path().join("scripts/gates/l7r-gate.sh");
    let ask = |says: &str, listed: &Listed| {
        std::fs::write(&launcher, format!("#!/bin/sh\necho '{says}' >&2\nexit 2\n")).unwrap();
        start(d.path(), listed, "")
    };
    let why = ask("usage: l7r-shop-two-words tasks a|b ...", &listed).unwrap_err();
    let held = why.contains("does not know what it was asked") && why.contains("tasks a|b");
    assert!(held, "{why}");
    assert_eq!(
        ask("usage: check spec-rows <copy>", &listed).unwrap().code,
        2
    );
    assert_eq!(ask("a box is open", &listed).unwrap().code, 2);
    listed.command = "sh scripts/gates/l7r-gate.sh".to_owned();
    assert_eq!(
        ask("usage: l7r-shop-two-words tasks", &listed)
            .unwrap()
            .code,
        2
    );
}

// Catches a command's input read or its output kept on the way, its words parted, another folder than the caller's, and an exit changed.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_handed_over_has_the_callers_words_folder_input_and_output() {
    let dir = project("listed-handed", "run = \"sh run.sh a\"\n");
    let at = TempDir::new("listed-handed-at");
    let text =
        "fds=$(for n in 0 1 2; do readlink /proc/$$/fd/$n; done)\necho \"$fds\" > at\necho \"$1|$2\" >> at\nexit 5\n";
    script(at.path(), "run.sh", text);
    let words = ["b c".to_owned()];
    let given = handed((dir.path(), at.path()), ("checks", "run"), &words);
    assert_eq!(given, Ok(Some(5)));
    let ours = |n: i32| std::fs::read_link(format!("/proc/self/fd/{n}")).unwrap();
    let ours = [0, 1, 2].map(|n| ours(n).display().to_string());
    let told = std::fs::read_to_string(at.path().join("at")).unwrap();
    assert_eq!(told, format!("{}\na|b c\n", ours.join("\n")));
}

// Catches a program that never ran, or was ended before its answer, taken as one that passed.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_handed_over_that_gave_no_answer_is_an_error() {
    let dir = project(
        "listed-handed-gone",
        "gone = \"tools/gone\"\ncut = \"sh cut.sh\"\n",
    );
    // the shell's own pid, and no other
    script(dir.path(), "cut.sh", "kill -KILL $$\n");
    let asked = |name| handed((dir.path(), dir.path()), ("checks", name), &[]);
    assert!(asked("gone").unwrap_err().contains("could not be started"));
    assert!(asked("cut").unwrap_err().contains("a signal ended it"));
    assert!(asked("none").unwrap_err().contains("has no line `none`"));
    let bare = TempDir::new("listed-handed-bare");
    let none = handed((bare.path(), bare.path()), ("checks", "run"), &[]);
    assert_eq!(none, Ok(None));
}
