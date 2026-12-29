// The real hands against stand-ins: a shell script in `claude`'s place that writes a transcript, a guard and a `make` that answer from a
// scratch tree, and the runner's sweep over a cycle's ask.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::hands::{self, Real};
use super::super::{ask, sweep, Hands, Start};
use crate::dispatch::run::restart::At;
use crate::spec_cycle::Form;

const NOW: &str = "2026-12-28T20:00:00Z";
const LONG: Duration = Duration::from_secs(60);

struct World {
    dir: TempDir,
}

fn executable(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    // never written by this process: a file it wrote can be "Text file busy" while another test thread's fork holds it open
    karo_gate_core::write_executable(at, &format!("#!/bin/bash\n{text}"));
}

// A `claude` under `home` that writes the prompt and then its reply to its session's transcript: `reply` is shell, `$turn` the turn's
// number, `say` what writes a message.
fn claude(home: &Path, reply: &str) -> String {
    let opening = format!("export HOME='{}'\n", home.display());
    let rest = r#"while [ $# -gt 0 ]; do case $1 in --session-id|--resume) id=$2;; esac; shift; done
p="$HOME/.claude/projects/-t"; mkdir -p "$p"; prompt=$(cat)
turn=$(( $(cat "$HOME/turns" 2>/dev/null || echo 0) + 1 )); echo $turn > "$HOME/turns"
echo "$prompt" >> "$HOME/prompts"
say() { printf '{"type":"assistant","timestamp":"2026-12-28T20:00:0%sZ","message":{"id":"m%s","role":"assistant","usage":{"input_tokens":5,"output_tokens":2},"content":[{"type":"text","text":"%s"}]}}\n' $turn $turn "$1" >> "$p/$id.jsonl"; }
echo '{"type":"user","timestamp":"2026-12-28T20:00:00Z","message":{"role":"user","content":"MODE 2: go"}}' >> "$p/$id.jsonl"
"#;
    format!("{opening}{rest}{reply}\n")
}

impl World {
    fn new(tag: &str, reply: &str) -> Self {
        let w = Self {
            dir: karo_gate_core::checks::scratch(tag),
        };
        std::fs::create_dir_all(w.common()).unwrap();
        executable(&w.at("claude"), &claude(w.dir.path(), reply));
        w
    }
    fn at(&self, p: &str) -> PathBuf {
        self.dir.path().join(p)
    }
    fn common(&self) -> PathBuf {
        self.at("repo/.git")
    }
    fn env(&self) -> impl Fn(&str) -> Option<String> + Sync {
        let home = self.dir.path().to_path_buf();
        move |k| {
            let named = match k {
                "HOME" => home.clone(),
                crate::dispatch::PROGRAM => home.join("claude"),
                sweep::PROGRAM => home.join("cycle"),
                _ => return None,
            };
            Some(named.to_string_lossy().into_owned())
        }
    }
    fn with<T>(&self, silent: Duration, f: impl Fn(&Real<'_>) -> T) -> T {
        let (common, env, tree) = (self.common(), self.env(), self.at("tree"));
        let dir = self.at("cycle-dir");
        std::fs::create_dir_all(&tree).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        f(&Real {
            common: &common,
            env: &env,
            tree: &tree,
            feature: "900",
            dir,
            program: self.at("claude").to_string_lossy().into_owned(),
            silent,
            grace: Duration::from_millis(50),
        })
    }
    fn read(&self, p: &str) -> String {
        std::fs::read_to_string(self.at(p)).unwrap_or_default()
    }
}

fn start<'a>(agent: &'a str, resume: Option<&'a str>, form: Form) -> Start<'a> {
    Start {
        agent,
        prompt: "go",
        resume,
        form,
        name: "r",
    }
}

// An earlier reply still in the transcript is no reply to the resume.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.earlier_reply_skipped.
#[test]
fn a_drafter_is_resumed_and_its_new_reply_is_the_one_read() {
    let w = World::new("cycle-resume", r#"say "COMMIT: aaaaaa$turn x""#);
    w.with(LONG, |h| {
        let one = h.agent(start("spec-amend", None, Form::SpecAmend)).unwrap();
        assert_eq!(one.text.trim(), "COMMIT: aaaaaa1 x");
        let two = h
            .agent(start("spec-amend", Some(&one.id), Form::SpecAmend))
            .unwrap();
        assert_eq!((two.text.trim(), two.id), ("COMMIT: aaaaaa2 x", one.id));
    });
}

// A reviewer that ends on an interim message is asked once for its reply; its pass is logged and its verdict kept for the guard.
// Asserts CHECK_PASS_OWES_LEDGER_ROW.return_logged.
#[test]
fn a_reviewer_with_no_reply_is_asked_once_and_its_pass_is_logged() {
    let w = World::new(
        "cycle-nudge",
        r#"if [ $turn = 1 ]; then say "I will wait"; else say "FAITHFUL"; fi"#,
    );
    w.with(LONG, |h| {
        let said = h
            .agent(start("spec-fidelity", None, Form::SpecFidelity))
            .unwrap();
        assert_eq!(said.text.trim(), "FAITHFUL");
        assert!(w
            .read(&format!(
                "cycle-dir/session/subagents/agent-{}.jsonl",
                said.id
            ))
            .contains("FAITHFUL"));
        assert!(w.read("repo/.git/check-passes.jsonl").contains(&said.id));
    });
    assert!(w
        .read("prompts")
        .contains("Your last message was not your final reply"));
}

// An agent that says nothing for the ceiling is ended, and one that never wrote is not asked again.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept.
#[test]
fn a_silent_agent_is_ended() {
    let refused = |w: &World, silent| {
        w.with(silent, |h| {
            h.agent(start("spec-amend", None, Form::SpecAmend))
                .unwrap_err()
        })
    };
    let w = World::new("cycle-silent", "sleep 30");
    assert!(refused(&w, Duration::from_millis(100)).contains("gave no reply in form"));
    let w = World::new("cycle-dead", "rm -r \"$p\"");
    assert!(refused(&w, LONG).contains("gave no reply in form"));
    assert_eq!(w.read("turns").trim(), "1");
}

// Asserts LATER_ROUND_READS_DIFF.routed_to_verify.
#[test]
fn the_guard_routes_a_review_or_refuses_it_and_make_and_git_run_in_the_tree() {
    let w = World::new("cycle-guard", "");
    let guard = w.at("tree/scripts/hooks/karo-guard.sh");
    let ask = || w.with(LONG, |h| h.routed("MODE 2: x"));
    executable(&guard, "cat > \"${0%/scripts/*}/call\"");
    assert_eq!(
        ask().unwrap(),
        ("spec-fidelity".to_owned(), "MODE 2: x".to_owned())
    );
    let call: Value = serde_json::from_str(&w.read("tree/call")).unwrap();
    assert_eq!(
        (&call["tool_name"], &call["session_id"]),
        (&json!("Agent"), &Value::Null)
    );
    executable(
        &guard,
        r#"echo '{"hookSpecificOutput":{"updatedInput":{"subagent_type":"spec-fidelity-verify","prompt":"MODE 3"}}}'"#,
    );
    assert_eq!(
        ask().unwrap(),
        ("spec-fidelity-verify".to_owned(), "MODE 3".to_owned())
    );
    executable(
        &guard,
        "printf 'BLOCKED: round 6\\nits second line\\n' >&2; exit 2",
    );
    assert!(ask()
        .unwrap_err()
        .contains("BLOCKED: round 6\nits second line"));
    // a tree with none of our scripts asks the running build's, told that tree; where none is kept either, that is said
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    std::fs::remove_file(&guard).unwrap();
    let tools = w.at("tools");
    karo_text::env::set("KARO_TOOLS_DIR", &tools);
    assert!(ask().unwrap_err().contains("karo-guard.sh: "));
    executable(
        &tools.join("good/scripts/hooks/karo-guard.sh"),
        "echo \"for $KARO_PROJECT_TREE\" >&2; exit 2",
    );
    assert_eq!(
        ask().unwrap_err(),
        format!("for {}", w.at("tree").display())
    );
    std::fs::write(w.at("tree/Makefile"), "x:\n\t@echo made\n").unwrap();
    w.with(LONG, |h| {
        assert_eq!(h.make(&["x"]), (0, "made".to_owned()));
        assert_eq!(h.git(&["--version"]).0, 0);
    });
}

fn vars<'a>(of: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |k| {
        of.iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| (*v).to_owned())
    }
}

const ASKED: [(&str, &str); 3] = [("F", "900"), ("WHAT", "a point"), ("HEADING", "The GM")];

// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn an_ask_is_laid_down_once_a_feature() {
    let w = World::new("cycle-ask", "");
    let lay = |of: &[(&str, &str)]| ask::cli(&w.common(), &vars(of), NOW);
    assert_eq!(lay(&ASKED[1..]).code, 2);
    assert_eq!(lay(&ASKED).code, 0);
    assert!(lay(&ASKED).stderr.contains("already stands"));
    assert_eq!(ask::of(&ask::all(&w.common())[0]).heading, "The GM");
    let held = World::new("cycle-ask-held", "");
    std::fs::write(held.common().join("karo-spec-cycle"), "").unwrap();
    assert_eq!(ask::cli(&held.common(), &vars(&ASKED), NOW).code, 1);
}

// The runner starts an ask once and says its end, whether or not the cycle left a line.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop.
#[test]
fn the_runner_starts_an_ask_and_says_its_end() {
    let spoke = (
        "sleep 1; echo \"spec-cycle $4: FAITHFUL\"",
        "lane: spec-cycle 900: FAITHFUL",
    );
    for (does, line) in [spoke, ("sleep 1", "it ended with no line of report")] {
        let w = World::new("cycle-sweep", "");
        let (common, env, proc) = (w.common(), w.env(), Path::new("/proc"));
        let home = karo_text::layout::Layout::from_common(&common).coordinator();
        std::fs::create_dir_all(&home).unwrap();
        // told the coordinator's tree, which has no launcher of its own
        // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
        let told = format!(
            "[ \"$KARO_PROJECT_TREE\" = '{}' ] || exit 1",
            home.display()
        );
        executable(&w.at("cycle"), &format!("{told}\n{does}"));
        let at = At {
            common: &common,
            env: &env,
            now: NOW,
        };
        let none = At {
            common: &common,
            env: &|_| None,
            now: NOW,
        };
        assert!(sweep::sweep(at, proc).is_empty());
        assert_eq!(ask::cli(&common, &vars(&ASKED), NOW).code, 0);
        assert!(sweep::sweep(none, proc).is_empty());
        assert_eq!(sweep::sweep(at, proc)[0]["move"], sweep::STARTED);
        assert!(sweep::in_flight(&common, proc));
        assert!(sweep::sweep(at, proc).is_empty());
        while sweep::in_flight(&common, proc) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let made = sweep::sweep(at, proc);
        assert!(made[0]["line"].as_str().unwrap().contains(line), "{made:?}");
        assert_eq!(made[1]["move"], sweep::ENDED);
        assert!(ask::all(&common).is_empty());
    }
}

// The cycle whole: its tree made by `make`, its agents run, and the tree dropped once all is filed; each thing it lacks is said.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop.
#[test]
fn a_cycle_runs_from_its_ask_to_its_line() {
    let reply =
        r#"case $prompt in *"MODE 2: SPEC"*) say FAITHFUL;; *) say "COMMIT: aaaaaa$turn x";; esac"#;
    let w = World::new("cycle-whole", reply);
    let (common, env) = (w.common(), w.env());
    let go = |env: &(dyn Fn(&str) -> Option<String> + Sync)| hands::cli(&common, env, "900").stdout;
    assert!(go(&env).contains("no ask of this feature stands"));
    assert_eq!(ask::cli(&common, &vars(&ASKED), NOW).code, 0);
    let home = karo_text::layout::Layout::from_common(&common).coordinator();
    std::fs::create_dir_all(&home).unwrap();
    assert!(go(&env).contains("no tree"));
    let tree = home.with_file_name("paperwork-spec-cycle-900");
    let targets = "paperwork-tree:\n\t@mkdir -p ../paperwork-spec-cycle-900\npaperwork-tree-drop:\n\t@touch ../dropped\n";
    std::fs::write(home.join("Makefile"), targets).unwrap();
    assert!(go(&env).contains("no feature directory of 900"));
    let spec = tree.join("specs/open/features/900-x");
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(spec.join("spec.md"), "# x\n").unwrap();
    executable(&tree.join("scripts/hooks/karo-guard.sh"), "cat > /dev/null");
    let targets = "plan-delta:\n\t@echo \"no block of 900-x's plan is owed a review\"\nfile-staged ledger-owed:\n\t@true\n";
    std::fs::write(tree.join("Makefile"), targets).unwrap();
    assert!(go(&|_| None).contains("no program to start an agent with"));
    let line = go(&env);
    assert!(
        line.contains("spec-cycle 900: FAITHFUL at round 1"),
        "{line}"
    );
    assert!(home.with_file_name("dropped").exists());
}
