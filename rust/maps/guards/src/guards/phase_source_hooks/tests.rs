// The decider over a checkout, its git in memory. `tests/hooks/test-phase-source-hooks.sh` runs the guard as a hook.

use serde_json::{json, Value};

use super::{any_match, decide, judge, parent_of, stamp};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const OLD: &str = "map-data/old/stage.py";

// A checkout holding phase task T9's old module, its box open.
fn world(tag: &str, allow: &Value) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-phase-{tag}"));
    std::fs::create_dir_all(d.join("map-data/old")).unwrap();
    std::fs::create_dir_all(d.join("map-data/new")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/444-x")).unwrap();
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    assert!(karo_os::testkit::git::run(&at, &["init", "-q"]).ok());
    std::fs::write(format!("{at}/{OLD}"), "x\n").unwrap();
    std::fs::write(format!("{at}/map-data/new/fresh.py"), "x\n").unwrap();
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/444-x")),
        "- [ ] T9 rebuild\n- [x] T90 other\n",
    );
    let state =
        json!({"feature": "444-x", "task": "T9", "phase": "water", "files": [OLD], "allow": allow});
    std::fs::write(format!("{at}/.git/phase-sources.json"), state.to_string()).unwrap();
    let held = at;
    d.hold(held)
}

fn run(tool: &str, input: &Value, at: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "cwd": at, "tool_input": input}),
    };
    judge(
        &e,
        &Session::from_input(&e.input),
        at,
        &format!("{at}/.git/phase-sources.json"),
        "2026-11-08T00:00:00Z",
    )
}

fn bash(cmd: &str, at: &str) -> Vec<Answer> {
    run("Bash", &json!({"command": cmd}), at)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn a_read_of_a_held_file_is_refused_and_says_where_to_write_from() {
    let at = world("read", &json!([]));
    let got = run("Read", &json!({"file_path": format!("{at}/{OLD}")}), &at);
    assert!(refused(&got, "is the old code of `water`"));
    assert!(refused(
        &run("Read", &json!({"file_path": OLD}), &at),
        "old code"
    ));
    assert!(run("Read", &json!({"file_path": "other.py"}), &at).is_empty());
    assert!(refused(
        &run("Grep", &json!({"path": "map-data/old"}), &at),
        "old code"
    ));
    assert!(refused(
        &run("Glob", &json!({"path": OLD}), &at),
        "old code"
    ));
    assert!(run("Grep", &json!({"path": "map-data/new"}), &at).is_empty());
    assert!(run("Read", &json!({"file_path": "/outside/x"}), &at).is_empty());
}

#[test]
fn a_shell_read_is_refused_and_a_mention_is_not() {
    let at = world("shell", &json!([]));
    assert!(refused(&bash(&format!("cat {OLD}"), &at), "old code"));
    assert!(refused(&bash("grep -n x map-data/old/", &at), "old code"));
    assert!(refused(
        &bash(&format!("git show HEAD:{OLD}"), &at),
        "old code"
    ));
    assert!(bash(&format!("git rm {OLD}"), &at).is_empty());
    assert!(bash(&format!("make test-file FILE={OLD}"), &at).is_empty());
    assert!(bash("cat other.py", &at).is_empty());
}

#[test]
fn an_allowance_and_a_closed_task_release_the_file() {
    let at = world(
        "allow",
        &json!([{"file": OLD, "until": "2026-11-08T00:10:00Z"}, {"file": "z", "until": "2030"}]),
    );
    assert!(run("Read", &json!({"file_path": OLD}), &at).is_empty());
    let late = world(
        "late",
        &json!([{"file": OLD, "until": "2026-01-01T00:00:00Z"}]),
    );
    assert!(refused(
        &run("Read", &json!({"file_path": OLD}), &late),
        "old code"
    ));
    let closed = world("closed", &json!([]));
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{closed}/specs/open/features/444-x")),
        "- [x] T9 rebuild\n- [ ] T90 other\n",
    );
    assert!(run("Read", &json!({"file_path": OLD}), &closed).is_empty());
    std::fs::remove_dir_all(format!("{closed}/specs/open/features/444-x/tasks")).unwrap();
    assert!(run("Read", &json!({"file_path": OLD}), &closed).is_empty());
}

#[test]
fn the_escape_needs_a_reason() {
    let at = world("escape", &json!([]));
    assert!(bash(
        &format!("cat {OLD}  # PHASE_SOURCE_OK: replacing its thin wrapper"),
        &at
    )
    .is_empty());
    assert!(refused(
        &bash(&format!("cat {OLD}  # PHASE_SOURCE_OK"), &at),
        "with no reason"
    ));
}

#[test]
fn nothing_held_or_nowhere_to_look_passes() {
    let at = world("none", &json!([]));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Read", "tool_input": {"file_path": OLD}}),
    };
    let s = Session::from_input(&e.input);
    assert!(judge(&e, &s, &at, "/no/such/file", "now").is_empty());
    assert!(judge(
        &e,
        &s,
        "/tmp",
        &format!("{at}/.git/phase-sources.json"),
        "now"
    )
    .is_empty());
    std::fs::write(format!("{at}/.git/phase-sources.json"), "{").unwrap();
    assert!(run("Read", &json!({"file_path": OLD}), &at).is_empty());
    let nokey = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Read", "cwd": at}),
    };
    assert!(judge(
        &nokey,
        &Session::from_input(&nokey.input),
        &at,
        &format!("{at}/.git/phase-sources.json"),
        "now"
    )
    .is_empty());
    assert!(
        any_match(&format!("/no/such {at}/.git/phase-sources.json"))
            && any_match(&format!("{at}/*/phase-sources.json"))
            && !any_match(&format!("{at}/*/nothing"))
            && !any_match("/no/such/*/x")
    );
    assert_eq!((parent_of("a/b.py"), parent_of("b.py")), ("a", "."));
    assert_eq!(stamp().len(), 20);
    // the default glob names this host's checkouts, so what it answers is the host's and nothing is asserted of it
    let _host_answer = decide(&e, &s);
}

// The state's `derivation` set to `path`, as `make task-start` records it from the block's `derivation:` line.
fn with_derivation(at: &str, path: &str) {
    let state = json!({"feature": "444-x", "task": "T9", "phase": "water", "derivation": path, "files": [OLD], "allow": []});
    std::fs::write(format!("{at}/.git/phase-sources.json"), state.to_string()).unwrap();
}

// The compliant form a search refusal names (the text after `Search without them:`, without the other way that stands after it).
fn fix_of(got: &[Answer]) -> String {
    let [Answer::Refuse(text)] = got else {
        return String::new();
    };
    let line = text
        .lines()
        .find_map(|l| l.strip_prefix("Search without them:  "));
    let form = line.unwrap_or_default();
    let alone = form.strip_suffix("  (or a narrower path that holds none of them)");
    alone.unwrap_or(form).to_owned()
}

#[test]
fn a_search_over_a_parent_of_the_held_code_is_refused_unless_it_leaves_it_out() {
    // a recursive search of a parent prints the held file's lines while naming neither the file nor its directory
    let at = world("search", &json!([]));
    for input in [
        json!({"pattern": "x", "path": "map-data"}),
        json!({"pattern": "x"}),
        json!({"pattern": "x", "path": format!("{at}/map-data"), "output_mode": "content"}),
        json!({"pattern": "x", "path": "map-data", "glob": "!**/new/*"}),
        json!({"pattern": "x", "path": "map-data", "type": "nosuchtype"}),
    ] {
        let got = run("Grep", &input, &at);
        assert!(refused(&got, "Search without them"), "{input}");
    }
    for input in [
        json!({"pattern": "x", "path": "map-data", "glob": "!**/old/stage.py"}),
        json!({"pattern": "x", "path": "map-data", "glob": "!old"}),
        json!({"pattern": "x", "path": "map-data", "glob": "*.md"}),
        json!({"pattern": "x", "path": "map-data", "type": "rust"}),
        json!({"pattern": "x", "path": "map-data/new"}),
    ] {
        assert!(run("Grep", &input, &at).is_empty(), "{input}");
    }
    for cmd in [
        "grep -rn x map-data".to_owned(),
        "grep -rnE \"a|b\" map-data".to_owned(),
        "cd map-data && grep -rn x .".to_owned(),
        "grep -rn x".to_owned(),
        "grep -r -e x map-data/old/stage.py".to_owned(),
        "egrep -R x ./map-data/ 2>/dev/null | head".to_owned(),
        format!("grep -rn x {at}/map-data"),
        "grep -n x map-data/*/stage.py".to_owned(),
        "grep -rn x map-data/*".to_owned(),
        "cd . && \\\n grep -rn x \\\n map-data".to_owned(),
        "grep -rn x map-data --exclude-dir=new".to_owned(),
        "grep -rn x map-data --include='*.py'".to_owned(),
        "rg x".to_owned(),
        "rg -n x map-data/".to_owned(),
        "rg x map-data -g '!old/stage.py'".to_owned(),
        "rg x map-data -g '!stage.py' -g '*.py'".to_owned(),
        "rg x map-data/old/stage.py -g '!stage.py'".to_owned(),
        "rg x -t md -t py".to_owned(),
        "ag x map-data".to_owned(),
        "ag x map-data --ignore '**/stage.py'".to_owned(),
        "git grep -n x".to_owned(),
        "git grep x -- map-data".to_owned(),
        "git -C map-data grep x".to_owned(),
        "git --config-env a.b=HOME -C map-data grep x".to_owned(),
        "git grep x -- map-data ':!map-data/new'".to_owned(),
        "find map-data -name '*.py' -exec grep -n x {} +".to_owned(),
        "find map-data -not -path '*/new/*' -exec grep -n x {} \\;".to_owned(),
        "find map-data -name '*.py' -o -name '*.md' -exec grep x {} +".to_owned(),
        "find map-data -type f | xargs grep -n x".to_owned(),
        "find map-data -type f -print0 | xargs -0 -n 4 egrep -n x".to_owned(),
    ] {
        let got = bash(&cmd, &at);
        assert!(refused(&got, "Search without them"), "{cmd}: {got:?}");
    }
    for cmd in [
        "grep -rn x map-data --exclude=stage.py",
        "grep -rn x map-data --exclude-dir=old",
        "grep -rn x map-data --include='*.md'",
        "grep -n x map-data/old/stage.py --exclude=stage.py",
        "grep -rn x map-data/new",
        "grep x map-data",
        "ls map-data | grep x",
        "grep -rn x map-data --include=stage.py --exclude=stage.py",
        "rg x map-data -g '!**/old/stage.py'",
        "rg x map-data -g '!old'",
        "rg x map-data -g '*.py' -g '!stage.py'",
        "rg x map-data -g 'map-data/new/**'",
        "rg x -t rust",
        "rg x map-data -T py",
        "rg --files map-data",
        "cat list | rg x",
        "ag x map-data --ignore stage.py",
        "ag x map-data --ignore old/stage.py",
        "ag x map-data -G 'new/'",
        "ag -g stage map-data",
        "git grep x -- map-data ':!map-data/old'",
        "git grep x ':(top,exclude)map-data/old/stage.py'",
        "git grep x ':/map-data/new'",
        "find map-data -not -path '*/old/*' -exec grep x {} +",
        "find map-data ! -name stage.py -exec grep x {} +",
        "find map-data -path '*/old' -prune -o -name '*.py' -exec grep x {} +",
        "find map-data -name '*.md' -exec grep x {} +",
        "find map-data -exec grep --exclude=stage.py x {} +",
        "find map-data -type f",
        "find map-data -not -path '*/old/*' | xargs grep x",
        "echo map-data | xargs grep x",
    ] {
        assert!(bash(cmd, &at).is_empty(), "{cmd}: {:?}", bash(cmd, &at));
    }
    // an allowance lets its file be searched too
    let open = world(
        "search-allow",
        &json!([{"file": OLD, "until": "2026-11-08T00:10:00Z"}]),
    );
    assert!(bash("grep -rn x map-data", &open).is_empty());
}

#[test]
fn the_form_a_search_refusal_names_passes() {
    let at = world("search-fix", &json!([]));
    let grep_tool = run("Grep", &json!({"pattern": "x", "path": "map-data"}), &at);
    let glob = fix_of(&grep_tool);
    let value = glob
        .strip_prefix("glob: \"")
        .and_then(|g| g.strip_suffix('"'));
    let value = value.unwrap_or_default();
    assert!(run(
        "Grep",
        &json!({"pattern": "x", "path": "map-data", "glob": value}),
        &at
    )
    .is_empty());
    for cmd in [
        "grep -rn x map-data",
        "rg -n x map-data",
        "ag x map-data",
        "git grep -n x -- map-data",
        "git grep -n x",
    ] {
        let fix = fix_of(&bash(cmd, &at));
        let fixed = format!("{cmd} {fix}");
        assert!(bash(&fixed, &at).is_empty(), "{fixed}");
    }
    let fix = fix_of(&bash(
        "find map-data -name '*.py' -exec grep -n x {} +",
        &at,
    ));
    let fixed = format!("find map-data {fix} -name '*.py' -exec grep -n x {{}} +");
    assert!(bash(&fixed, &at).is_empty(), "{fixed}");
    let refusal = bash("grep -rn x map-data", &at);
    assert!(refused(&refusal, "map-data/old/stage.py") && refused(&refusal, "--exclude=stage.py"));
}

#[test]
fn the_prescribed_command_and_a_listing_are_not_reads() {
    // a task deleting the old module needs the `make phase-read` the refusal prescribes, piped or not, and a `git diff --stat`
    let at = world("listing", &json!([]));
    for cmd in [
        format!("make phase-read FILE={OLD} WHY=\"to grep its callers\""),
        format!("make phase-read FILE={OLD} WHY=\"the thin wrapper\" 2>&1 | tail -3"),
        "git diff --stat map-data/old/".to_owned(),
        "git diff --name-only map-data/old | head".to_owned(),
        "git diff --name-status HEAD -- map-data/old/stage.py | tail -2".to_owned(),
        "git log --stat --oneline -3 -- map-data/old/ | head".to_owned(),
        "git status --short map-data/old/ | tail -5".to_owned(),
    ] {
        assert!(bash(&cmd, &at).is_empty(), "{cmd}: {:?}", bash(&cmd, &at));
    }
    for cmd in [
        format!("make phase-read FILE={OLD} WHY=\"a b\" && cat {OLD}"),
        "git diff --stat map-data/old/ && git diff map-data/old/".to_owned(),
        "git diff --stat -p map-data/old/".to_owned(),
        "git log -p map-data/old/ | head".to_owned(),
        "find map-data/old | xargs cat".to_owned(),
    ] {
        assert!(refused(&bash(&cmd, &at), "old code"), "{cmd}");
    }
}

#[test]
fn the_refusal_names_the_derivation_the_task_recorded_or_none() {
    // a path guessed from the stage's name would send the reader after a file that does not exist
    let at = world("derivation", &json!([]));
    let read = || run("Read", &json!({"file_path": OLD}), &at);
    let none = read();
    assert!(!refused(&none, "water_greenfield.derivation.md"));
    // it sends the reader to the task's own file, where alone its words are
    let own = "specs/open/features/444-x/tasks/F444.T9.md";
    assert!(refused(&none, "no `derivation: <path>` line") && refused(&none, own));
    assert!(!refused(&none, "plan.md"));
    std::fs::create_dir_all(format!("{at}/specs/open/features/444-x/derivations")).unwrap();
    std::fs::write(
        format!("{at}/specs/open/features/444-x/derivations/T9-water.md"),
        "d\n",
    )
    .unwrap();
    with_derivation(&at, "specs/open/features/444-x/derivations/T9-water.md");
    assert!(refused(
        &read(),
        "Write it from:  specs/open/features/444-x/derivations/T9-water.md"
    ));
    assert!(refused(
        &bash("grep -rn x map-data", &at),
        "Write it from:  specs/open/features/444-x/derivations/T9-water.md"
    ));
    with_derivation(&at, "specs/open/features/444-x/derivations/gone.md");
    let gone = read();
    let missing = "specs/open/features/444-x/derivations/gone.md, which is not in the checkout";
    assert!(refused(&gone, missing) && !refused(&gone, "Write it from:  "));
    // the stage's greenfield derivation, where the feature has one and the task recorded none
    std::fs::create_dir_all(format!("{at}/specs/open/features/444-x/phases")).unwrap();
    std::fs::write(
        format!("{at}/specs/open/features/444-x/phases/water_greenfield.derivation.md"),
        "d\n",
    )
    .unwrap();
    with_derivation(&at, "");
    assert!(refused(
        &read(),
        "Write it from:  specs/open/features/444-x/phases/water_greenfield.derivation.md"
    ));
}

#[test]
fn each_form_of_a_search_is_read() {
    // the shell's words as bash reads them, each tool's flags, the globs and the paths - the forms the cases above do not reach
    let at = world("forms", &json!([]));
    assert_eq!(fix_of(&[]), "");
    for cmd in [
        "grep -rn \"a\\\"b\" map-data",
        "LC_ALL=C grep -rn x map-data",
        "sudo env grep -rn x map-data",
        "grep -rn x map-data 2> /dev/null",
        "grep -rn x map-data map-data",
        "grep -rn x map-d*",
        "grep -n x map-data/old/stag?.py",
        "grep -rnA3 x map-data",
        "grep -d recurse x map-data",
        "cd map-data && git grep x diagram",
        "git -c core.x=1 grep x",
        "git --no-pager grep x",
        "grep -rn -- x map-data",
        "cd map-data && git grep x HEAD:./old",
        "find -L map-data -exec grep x {} +",
        "cd map-data && find -name '*.py' -exec grep x {} +",
        "rg x map-data -g '!**/{new,zzz}/[!a]tage.py'",
        "rg x map-data -g '!**/{old'",
        "rg x map-data -g '!**/[old'",
    ] {
        let got = bash(cmd, &at);
        assert!(refused(&got, "Search without them"), "{cmd}: {got:?}");
    }
    for cmd in [
        "grep -rn x scripts/*",
        "rg x map-data -g '!**/{old,zzz}/[st]tage.py'",
        "rg x map-data -g '!**/[!a]ld/stage.py'",
        "ag x map-data --ignore old",
        "bash scripts/run.sh map-data",
        "git log --stat -U3 map-data/old/ | head",
    ] {
        let got = bash(cmd, &at);
        assert!(!refused(&got, "Search without them"), "{cmd}: {got:?}");
    }
    // two held files: the Grep tool's fix names both in one glob, and passes
    let two = world("forms-two", &json!([]));
    std::fs::write(format!("{two}/map-data/old/more.py"), "x\n").unwrap();
    let state = json!({"feature": "444-x", "task": "T9", "phase": "water", "files": [OLD, "map-data/old/more.py"], "allow": []});
    std::fs::write(format!("{two}/.git/phase-sources.json"), state.to_string()).unwrap();
    let glob = fix_of(&run(
        "Grep",
        &json!({"pattern": "x", "path": "map-data"}),
        &two,
    ));
    assert_eq!(glob, "glob: \"!**/{old/stage.py,old/more.py}\"");
    let value = "!**/{old/stage.py,old/more.py}";
    let input = json!({"pattern": "x", "path": "map-data", "glob": value});
    assert!(run("Grep", &input, &two).is_empty());
}

#[test]
fn what_a_search_or_listing_hides_is_still_judged() {
    // a listing that prints content, a search the parser cannot place, a glob a tool reads literally or without case, and a search inside
    // quotes
    let at = world("hidden", &json!([]));
    for cmd in [
        "git show --stat HEAD:map-data/old/stage.py",
        "git status -v map-data/old/ | head",
        "git log --stat --cc map-data/old/ | head",
        "git grep x HEAD:map-data/old",
        "git grep -n x HEAD",
        "git grep -n x HEAD -- map-data",
        "grep -rn x map-data --exclude='*.{py,md}'",
        "find map-data -not -name '*.{py,md}' -exec grep x {} +",
        "ag x map-data --ignore '*.{py,md}'",
        "git grep x -- map-data ':(exclude)*.{py,md}'",
        "rg x map-data --iglob '*.PY'",
        "echo \"$(grep -rn x map-data)\"",
        "bash -c 'grep -rn x map-data'",
        "grep -n map-data/old/stage.py map-data/old/",
    ] {
        assert!(refused(&bash(cmd, &at), "old code"), "{cmd}");
    }
    for input in [
        json!({"pattern": "x", "path": "map-data", "glob": "*.md *.py"}),
        json!({"pattern": "x", "path": "map-data", "glob": "*.md,*.py"}),
    ] {
        assert!(refused(&run("Grep", &input, &at), "old code"), "{input}");
    }
    for cmd in [
        "rg x map-data -g '!**/{old,zzz}/stage.py'",
        "rg x map-data --iglob '!**/OLD/stage.py'",
        "git grep -n x HEAD -- map-data ':!map-data/old'",
        "bash -c 'grep -rn x map-data --exclude=stage.py'",
        "echo \"$(grep -rn x map-data/new)\"",
    ] {
        assert!(bash(cmd, &at).is_empty(), "{cmd}: {:?}", bash(cmd, &at));
    }
}

#[test]
fn a_find_whose_results_feed_a_reader_is_a_read() {
    // a find feeding a reader through xargs (whatever sits between), through `$(...)` or backticks, or by -exec prints the held code
    // without the held file's name in the command, so the whole-command rule cannot see it
    let at = world("find-feeds", &json!([]));
    for cmd in [
        "find map-data -name '*.py' | sort | xargs grep -n x",
        "cat $(find map-data -name '*.py')",
        "find map-data -type f | xargs cat",
        "find map-data -name '*.py' -exec cat {} +",
        "head -5 `find map-data -type f`",
        "less \"$(find map-data -type f)\"",
        "find map-data -type f | grep py | xargs -n 1 sed -n 1,9p",
    ] {
        let got = bash(cmd, &at);
        let fix = "Search without them:  -not -path '*/old/stage.py'";
        assert!(refused(&got, fix), "{cmd}: {got:?}");
    }
    for cmd in [
        "find map-data -name '*.py'",
        "find map-data -name '*.py' | wc -l",
        "find map-data -type f | sort",
        "find map-data -type f | xargs wc -l",
        "find map-data -not -path '*/old/stage.py' | sort | xargs grep -n x",
        "cat $(find map-data -not -path '*/old/*' -type f)",
        "find map-data ! -path '*/old/*' -type f | xargs cat",
        "find map-data -path '*/old' -prune -o -name '*.py' -exec cat {} +",
        "wc -l $(find map-data -type f)",
    ] {
        let got = bash(cmd, &at);
        assert!(got.is_empty(), "{cmd}: {got:?}");
    }
}

#[test]
fn a_reader_fed_by_any_producer_or_a_glob_is_a_read() {
    // a reader fed by a lister other than find, by a list nobody can read here, or by a shell glob into the held directory prints the
    // held code too
    let at = world("producers", &json!([]));
    for cmd in [
        "ls -R map-data | xargs cat",
        "ls map-data/old/* | xargs cat",
        "git ls-files map-data | xargs cat",
        "git ls-files | xargs grep -n x",
        "cat $(git ls-files map-data)",
        "tree -fi map-data | xargs cat",
        "cat map-data/old/*",
        "head -3 map-data/*/stage.py",
        "fd py map-data | xargs cat",
        "cat list.txt | xargs cat",
        "xargs cat < list.txt",
        "ls map-data/old | sort | xargs -I{} cat map-data/old/{}",
        "locate stage.py | xargs cat",
        "git diff --name-only | xargs cat",
    ] {
        let got = bash(cmd, &at);
        assert!(refused(&got, "Search without them:  "), "{cmd}: {got:?}");
    }
    for cmd in [
        "ls -R map-data --ignore=stage.py | xargs cat",
        "git ls-files map-data ':!map-data/old' | xargs cat",
        "git ls-files | xargs grep -n x --exclude=stage.py",
        "tree -fi map-data -I stage.py | xargs cat",
        "fd py map-data -E stage.py | xargs cat",
        "cat map-data/new/*",
        "ls map-data/new/* | xargs cat",
        "echo map-data/new/fresh.py | xargs cat",
        "git ls-files map-data | wc -l",
        "ls -R map-data | sort",
        "git ls-files | xargs wc -l",
        "cd map-data/new && cat list.txt | xargs cat",
        "cat $(git rev-parse --show-toplevel)/README.md",
        "head \"$(pwd)/notes.txt\"",
    ] {
        let got = bash(cmd, &at);
        assert!(got.is_empty(), "{cmd}: {got:?}");
    }
}

// A checkout holding the parked crate (`homesteads`, `track`), the phases' `lib.rs`, and a transcript where the GM resumed one.
fn parked_world(tag: &str) -> karo_os::tempdir::Held<(String, String)> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-parked-{tag}"));
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    std::fs::create_dir_all(format!("{at}/rust/parked/src")).unwrap();
    std::fs::create_dir_all(format!("{at}/rust/phases/src")).unwrap();
    assert!(karo_os::testkit::git::run(&at, &["init", "-q"]).ok());
    for f in ["homesteads.rs", "track.rs"] {
        std::fs::write(format!("{at}/rust/parked/src/{f}"), "").unwrap();
    }
    std::fs::write(format!("{at}/rust/phases/src/lib.rs"), "mod seat;\n").unwrap();
    let tr = format!("{at}/tr.jsonl");
    let said =
        json!({"type": "user", "message": {"content": "ok, go ahead with the homesteads now"}});
    std::fs::write(&tr, format!("{said}\n")).unwrap();
    d.hold((at, tr))
}

fn parked_run(tool: &str, input: &Value, at: &str, tr: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "cwd": at, "transcript_path": tr, "tool_input": input}),
    };
    judge(
        &e,
        &Session::from_input(&e.input),
        at,
        "/nowhere/phase-sources.json",
        "2026-11-22T00:00:00Z",
    )
}

#[test]
fn a_parked_stage_moved_into_the_phases_is_refused_naming_the_ruling() {
    let w = parked_world("move");
    let (at, tr) = (&w.0, &w.1);
    let ruling = "2026-11-21, stop before the parked hamlet stages (T244)";
    let git_mv = parked_run(
        "Bash",
        &json!({"command": "git mv rust/parked/src/homesteads.rs rust/phases/src/"}),
        at,
        tr,
    );
    assert!(refused(
        &git_mv,
        "a write moving `homesteads` into rust/phases/src/"
    ));
    assert!(refused(&git_mv, ruling));
    assert!(refused(
        &git_mv,
        "GM_RESUMED=\"<the GM's words resuming it>\""
    ));
    let write = parked_run(
        "Write",
        &json!({"file_path": format!("{at}/rust/phases/src/track.rs"), "content": "x"}),
        at,
        tr,
    );
    assert!(refused(&write, "a write moving `track`"));
    let edit = parked_run(
        "Edit",
        &json!({"file_path": format!("{at}/rust/phases/src/track/law.rs"), "old_string": "", "new_string": "x"}),
        at,
        tr,
    );
    assert!(refused(&edit, "a write moving `track`"));
    // a mention, a read, a stage not parked: nothing
    let mention = parked_run(
        "Bash",
        &json!({"command": "echo git mv rust/parked/src/homesteads.rs rust/phases/src/"}),
        at,
        tr,
    );
    assert!(mention.is_empty());
    let read = parked_run(
        "Read",
        &json!({"file_path": format!("{at}/rust/parked/src/homesteads.rs")}),
        at,
        tr,
    );
    assert!(read.is_empty());
    let seat = parked_run(
        "Write",
        &json!({"file_path": format!("{at}/rust/phases/src/seat.rs"), "content": "x"}),
        at,
        tr,
    );
    assert!(seat.is_empty());
    let other = parked_run(
        "NotebookEdit",
        &json!({"file_path": format!("{at}/rust/phases/src/track.rs")}),
        at,
        tr,
    );
    assert!(other.is_empty());
}

#[test]
fn a_parked_stage_declared_in_the_phases_lib_rs_is_refused() {
    let w = parked_world("declare");
    let (at, tr) = (&w.0, &w.1);
    let lib = format!("{at}/rust/phases/src/lib.rs");
    let edit = parked_run(
        "Edit",
        &json!({"file_path": lib, "old_string": "mod seat;", "new_string": "mod homesteads;\nmod seat;"}),
        at,
        tr,
    );
    assert!(refused(
        &edit,
        "a write declaring `homesteads` in rust/phases/src/lib.rs"
    ));
    let write = parked_run(
        "Write",
        &json!({"file_path": lib, "content": "mod seat;\npub mod track;\n"}),
        at,
        tr,
    );
    assert!(refused(&write, "a write declaring `track`"));
    let edits = json!([{"old_string": "a", "new_string": "b"}, {"old_string": "mod seat;", "new_string": "mod seat;\nmod track;"}]);
    let multi = parked_run(
        "MultiEdit",
        &json!({"file_path": lib, "edits": edits}),
        at,
        tr,
    );
    assert!(refused(&multi, "a write declaring `track`"));
    let shell = parked_run(
        "Bash",
        &json!({"command": format!("echo 'mod track;' >> {lib}")}),
        at,
        tr,
    );
    assert!(refused(&shell, "a write declaring `track`"));
    let untouched = parked_run(
        "Edit",
        &json!({"file_path": lib, "old_string": "mod seat;", "new_string": "mod seat; // the seat"}),
        at,
        tr,
    );
    assert!(untouched.is_empty());
    let no_input = judge(
        &Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Edit"}),
        },
        &Session::from_input(&json!({})),
        at,
        "/nowhere",
        "2026",
    );
    assert!(no_input.is_empty());
}

#[test]
fn the_gm_s_words_resume_a_stage_and_are_recorded() {
    let w = parked_world("resume");
    let (at, tr) = (&w.0, &w.1);
    let mv = "git mv rust/parked/src/homesteads.rs rust/phases/src/";
    // words the GM never wrote, or too few: refused
    let invented = parked_run(
        "Bash",
        &json!({"command": format!("GM_RESUMED=\"carry on with the stage\" {mv}")}),
        at,
        tr,
    );
    assert!(refused(
        &invented,
        "in no message the GM wrote in this session"
    ));
    let short = parked_run(
        "Bash",
        &json!({"command": format!("GM_RESUMED=yes {mv}")}),
        at,
        tr,
    );
    assert!(refused(&short, "under three words"));
    let start = parked_run(
        "Bash",
        &json!({"command": "GM_RESUMED=\"carry on with the stage\" make task-start F=444 T=T30"}),
        at,
        tr,
    );
    assert!(refused(&start, "in no message the GM wrote"));
    // words the GM wrote: the move passes, recorded, and the stage's lib.rs line then passes with no words
    let start_ok = parked_run(
        "Bash",
        &json!({"command": "GM_RESUMED=\"go ahead with the homesteads\" make task-start F=444 T=T30"}),
        at,
        tr,
    );
    assert!(start_ok.is_empty());
    let moved = parked_run(
        "Bash",
        &json!({"command": format!("GM_RESUMED=\"go ahead with the homesteads\" {mv}")}),
        at,
        tr,
    );
    assert!(moved.is_empty());
    let row = std::fs::read_to_string(format!("{at}/.git/parked-resumed.jsonl")).unwrap();
    assert!(row.contains("\"stage\": \"homesteads\""), "{row}");
    let lib = format!("{at}/rust/phases/src/lib.rs");
    let declared = parked_run(
        "Edit",
        &json!({"file_path": lib, "old_string": "mod seat;", "new_string": "mod homesteads;\nmod seat;"}),
        at,
        tr,
    );
    assert!(declared.is_empty());
    // another stage stays held
    let track = parked_run(
        "Edit",
        &json!({"file_path": lib, "old_string": "mod seat;", "new_string": "mod seat;\nmod track;"}),
        at,
        tr,
    );
    assert!(refused(&track, "`track`"));
}

// A reader spelled by its path, or past a `\` or a wrapper, is read as its bare name is.
#[test]
fn a_reader_is_read_however_it_is_spelled() {
    let at = world("spelled", &json!([]));
    // `flock <lock>` and `time -f FMT` carry words of their own before the command
    for s in [
        "\\",
        "/usr/bin/",
        "command ",
        "env -i ",
        "nice -n 5 ",
        "flock /tmp/x ",
        "time -f %e ",
    ] {
        for cmd in [
            format!("{s}cat {OLD}"),
            format!("{s}grep -rn x map-data"),
            format!("{s}git show HEAD:{OLD}"),
            format!("find map-data -type f | xargs {s}cat"),
        ] {
            assert!(refused(&bash(&cmd, &at), "old code"), "{cmd}");
        }
        let left_out = format!("{s}grep -rn x map-data --exclude-dir=old");
        assert!(bash(&left_out, &at).is_empty(), "{left_out}");
    }
    assert!(refused(
        &bash(&format!("ls; \"cat\" {OLD}"), &at),
        "old code"
    ));
    assert!(bash("command -v grep", &at).is_empty());
    assert!(bash(&format!("ls rust/cat {OLD}"), &at).is_empty());
}

#[test]
fn a_tree_of_the_new_layout_reads_the_checkout_s_hold() {
    // a tree of the develop branch layout has a `.git` FILE; the hold `make task-start` wrote is in the common directory the layout
    // resolver names from the files alone, and the task's box is read in the tree itself
    karo_os::log::quiet();
    let checkout = karo_os::testkit::new_layout("guard-phase-layout", true);
    let tree = checkout.join(".worktrees/b1");
    std::fs::create_dir_all(tree.join("map-data/old")).unwrap();
    std::fs::create_dir_all(tree.join("specs/open/features/444-x")).unwrap();
    std::fs::write(tree.join(OLD), "x\n").unwrap();
    karo_os::testkit::tasks::put(
        &tree.join("specs/open/features/444-x"),
        "- [ ] T9 rebuild\n",
    );
    let state =
        json!({"feature": "444-x", "task": "T9", "phase": "water", "files": [OLD], "allow": []});
    let hold = checkout.join(".git/phase-sources.json");
    std::fs::write(&hold, state.to_string()).unwrap();
    let at = tree.to_string_lossy().into_owned();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Read", "cwd": at, "tool_input": {"file_path": OLD}}),
    };
    let got = judge(
        &e,
        &Session::from_input(&e.input),
        &at,
        &hold.to_string_lossy(),
        "2026-11-08T00:00:00Z",
    );
    assert!(refused(&got, "is the old code of `water`"));
    // a directory that is no tree of any repository holds nothing
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Read", "cwd": "/no/such/tree", "tool_input": {"file_path": OLD}}),
    };
    assert!(judge(
        &none,
        &Session::from_input(&none.input),
        "/no/such/tree",
        &hold.to_string_lossy(),
        "now"
    )
    .is_empty());
}

// The task's box, and a derivation recorded before its feature moved, are read where the feature stands now.
#[test]
fn a_moved_feature_s_derivation_is_named_where_it_stands() {
    let at = world("derivation-moved", &json!([]));
    std::fs::create_dir_all(format!("{at}/specs/open/features/444-x/derivations")).unwrap();
    std::fs::write(
        format!("{at}/specs/open/features/444-x/derivations/d.md"),
        "d\n",
    )
    .unwrap();
    with_derivation(&at, "specs/open/features/444-x/derivations/d.md");
    let new = "specs/open/features/444-x";
    std::fs::create_dir_all(format!("{at}/specs/open/features")).unwrap();
    std::fs::rename(
        format!("{at}/specs/open/features/444-x"),
        format!("{at}/{new}"),
    )
    .unwrap();
    let read = || run("Read", &json!({"file_path": OLD}), &at);
    let named = format!("Write it from:  {new}/derivations/d.md");
    assert!(refused(&read(), &named));
    with_derivation(&at, "");
    let none = read();
    assert!(refused(&none, &format!("{new}/tasks/F444.T9.md")));
}

// Catches a hold for a standalone task, whose home has no tasks.md, read as no hold, so that its old code may be read.
#[test]
fn a_standalone_task_s_hold_stands_while_its_file_is_open() {
    let at = world("standalone", &json!([]));
    let held = json!({"feature": "standalone-tasks", "task": "S9", "phase": "water", "files": [OLD], "allow": []});
    std::fs::write(format!("{at}/.git/phase-sources.json"), held.to_string()).unwrap();
    let home = format!("{at}/specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let file = format!("{home}/S9.md");
    std::fs::write(&file, "---\nid: S9\ntitle: rebuild\n---\n").unwrap();
    let read = || run("Read", &json!({"file_path": OLD}), &at);
    assert!(refused(&read(), "is the old code of `water`"));
    std::fs::remove_file(&file).unwrap();
    assert!(read().is_empty());
}
