use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use l7r_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::*;

// A repository whose Makefile, hand-in, brief and builder files hold one step or more each, its list on `develop` with a row for
// every one and one step the GM had taken out.
struct World {
    dir: TempDir,
}

const MAKEFILE: &str = "builder-checks:\n\t@g=scripts/gates/l7r-gate.sh; \"$$g\" rust format $(if $(filter 1,$(BUILDER_LINT)),; \"$$g\" rust lint)\n";

fn git(root: &Path, args: &[&str]) {
    let set = ["-c", "user.name=t", "-c", "user.email=t@t"];
    l7r_gate_core::ci::fixtures::git(root, &[&set, args].concat());
}

fn answered(step: &str, minutes: f64) -> Value {
    json!({"step": step, "does": "d", "catches": "c", "seen": "s", "minutes_day": minutes, "measured": "m", "later": "l", "approved": "a", "waited": "blocking", "gb_min_day": 0,
           "should": 0.5, "should_sum": "a git status", "takes": 0.6, "logged": [], "commands": [], "bytes": 0})
}

impl World {
    fn new(tag: &str) -> Self {
        let w = Self {
            dir: TempDir::new(tag),
        };
        w.put("Makefile", MAKEFILE);
        w.put(
            "rust/gate/crates/land_hand_in/src/hand_in.rs",
            "stepped(&f, \"apply\", began, 0);\n",
        );
        w.put(
            "rust/gate/crates/land_hand_in/src/hand_in/turn.rs",
            "f.part(\"turn\", began);\n",
        );
        w.put(
            "rust/gate/crates/land_hand_in/src/hand_in/tests.rs",
            "f.part(\"of a test\", began);\n",
        );
        w.put(
            "rust/gate/crates/task_brief/src/builder_brief.rs",
            "// `make unsaid`\n\"HAND IN: `make builder-done`\"\n",
        );
        w.put(
            "rust/gate/crates/task_brief/src/builder_brief/more.rs",
            "\"\"\n",
        );
        for f in [
            "docs/instructions/builder/common.md",
            ".claude/agents/builder.md",
            "docs/instructions/builder-report-format.md",
        ] {
            w.put(f, "short\n");
        }
        let mut rows: Vec<Value> = [
            "builder-checks: rust format",
            "builder-done: apply",
            "builder-done: part turn",
            "brief",
        ]
        .iter()
        .map(|s| answered(s, 1.0))
        .collect();
        rows[0]["logged"] = json!(["builder-checks:format"]);
        rows[0]["runs_day"] = json!(1);
        rows[3]["commands"] = json!(["builder-done"]);
        rows.extend(
            [
                "docs/instructions/builder/common.md",
                ".claude/agents/builder.md",
                "docs/instructions/builder-report-format.md",
            ]
            .iter()
            .map(|f| answered(&format!("read: {f}"), 0.0)),
        );
        let mut lint = answered("builder-checks: rust lint", 0.0);
        lint["state"] = json!("out");
        rows.push(lint);
        w.list(&rows);
        l7r_gate_core::ci::fixtures::held(w.root(), &["-b", "develop"]);
        git(w.root(), &["add", "-A"]);
        git(w.root(), &["commit", "-qm", "base"]);
        w
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn put(&self, name: &str, text: &str) {
        let at = self.root().join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn list(&self, rows: &[Value]) {
        self.put(LIST, &json!({ "steps": rows }).to_string());
    }

    fn rows(&self) -> Vec<Value> {
        list::read(self.root()).unwrap()
    }

    fn ask(&self, more: &[&str]) -> Outcome {
        let mut args = vec![self.root().display().to_string()];
        args.extend(more.iter().map(|m| (*m).to_owned()));
        cli(&args)
    }

    // What the check says is wrong: what stops promotion, then what is to be filed.
    fn wrong(&self) -> (i32, Vec<String>) {
        let got = self.ask(&[]);
        let filed = got.stdout.lines().chain(got.stderr.lines());
        let filed = filed.filter_map(|l| l.strip_prefix(FILED));
        let filed = filed.map(|l| serde_json::from_str::<Value>(l).unwrap());
        let filed = filed.map(|r| r["what"].as_str().unwrap().to_owned());
        let plain = |l: &&str| !l.starts_with(FILED);
        let held: Vec<&str> = got.stderr.lines().filter(plain).collect();
        let all = [held.join("\n")].into_iter().chain(filed);
        (got.code, all.filter(|t| !t.is_empty()).collect())
    }

    // All that is wrong, as one text.
    fn said(&self) -> String {
        self.wrong().1.join("\n")
    }

    // The one problem that stops promotion, holding each of `words`.
    fn refused(&self, words: &[&str]) {
        let (code, said) = self.wrong();
        let said = said.concat();
        assert_eq!(code, 1, "{said}");
        // the last words are read by promotion too (`snapshot/red/shut_in.rs`)
        assert!(said.contains(" 1 problem(s)"), "{said}");
        assert!(said.contains("that stop promotion. First ask"), "{said}");
        for w in words {
            assert!(said.contains(w), "{w}: {said}");
        }
    }

    // The one problem to be filed, holding each of `words`, which stops nobody.
    fn filed(&self, words: &[&str]) {
        let (code, said) = self.wrong();
        assert_eq!((code, said.len()), (0, 1), "{said:?}");
        for w in words {
            assert!(said[0].contains(w), "{w}: {said:?}");
        }
    }

    fn lane(&self) -> PathBuf {
        self.root().join(".git/l7r-lane")
    }
}

// A tree on a base from before the list's move holds it in the settings folder, and a promotion runs develop's shared build on any tree:
// r746 was one turned red by a build finding no list. This build reads and writes it at whichever place holds it.
// Asserts BUILDER_STEP_WEIGHED.asked_at_promotion
#[test]
fn the_list_is_read_and_judged_in_the_settings_folder_and_beside_its_check() {
    let w = World::new("steps-moved");
    assert!(w.root().join(LIST).exists());
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    let before = ".settings/builder-steps.json";
    w.put(before, "");
    std::fs::rename(w.root().join(LIST), w.root().join(before)).unwrap();
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    let step = "builder-checks: rust lint";
    assert_eq!(w.ask(&["--judge", step, "adopt", "r746"]).code, 0);
    assert!(!w.root().join(LIST).exists());
    let text = std::fs::read_to_string(w.root().join(before)).unwrap();
    assert!(text.contains("\"by\": \"r746\""), "{text}");
}

// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_step_with_no_row_is_filed_until_a_reader_adopts_its_row_and_a_refused_one_stops_promotion() {
    let w = World::new("steps-new");
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    w.put(
        "Makefile",
        &MAKEFILE.replace("rust format", "rust format; \"$$g\" check extra ."),
    );
    w.filed(&["builder-checks: check extra", "has no row"]);
    let mut rows = w.rows();
    rows.push(answered("builder-checks: check extra", 3.0));
    w.list(&rows);
    w.filed(&["no reader has adopted", "builder-step-check"]);
    let step = "builder-checks: check extra";
    assert_eq!(w.ask(&["--judge", step, "refuse", "r1"]).code, 0);
    w.refused(&["was refused by its reader (r1)"]);
    assert_eq!(w.ask(&["--judge", step, "adopt", "r2"]).code, 0);
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    // an answer changed after the verdict is not the one adopted
    let mut rows = w.rows();
    rows.last_mut().unwrap()["minutes_day"] = json!(1);
    w.list(&rows);
    w.filed(&["no reader has adopted"]);
}

// A step let in with no sum, or one far above it that nobody goes on with, would be paid by every builder unseen.
// Asserts BUILDER_STEP_WEIGHED.should_stated
#[test]
fn a_new_step_says_what_it_should_take_and_one_far_above_names_an_open_task() {
    let w = World::new("steps-should");
    w.put(
        "Makefile",
        &MAKEFILE.replace("rust format", "rust format; \"$$g\" check extra ."),
    );
    let step = "builder-checks: check extra";
    let had = w.rows();
    let with = |set: &[(&str, Value)]| {
        let mut row = answered(step, 3.0);
        for (k, v) in set {
            row[*k] = v.clone();
        }
        let rows: Vec<Value> = had.iter().cloned().chain([row]).collect();
        w.list(&rows);
        assert_eq!(w.ask(&["--judge", step, "adopt", "r1"]).code, 0);
    };
    for (field, none) in [
        ("should", json!(0)),
        ("should", json!("a second")),
        ("should_sum", json!(" ")),
        ("takes", Value::Null),
    ] {
        with(&[(field, none)]);
        w.filed(&["does not say what it should take", "should_sum"]);
    }
    with(&[("takes", json!(4.9))]);
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    for (id, at) in [
        ("S7", "open"),
        ("S8", "closed"),
        ("F9.T1", "open/9-a/closed"),
    ] {
        w.put(&format!("specs/{at}/standalone-tasks/{id}.md"), "a task\n");
    }
    git(w.root(), &["add", "specs"]);
    for task in ["", "S8", "F9.T1", "*"] {
        with(&[("takes", json!(5)), ("task", json!(task))]);
        w.filed(&["10 times the 0.5 it should", "names no open task"]);
    }
    with(&[("takes", json!(5)), ("task", json!("S7"))]);
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    // a page is read by the model, and takes no processor
    let mut rows = had.clone();
    rows.push(answered("read: docs/more.md", 0.0));
    rows.last_mut().unwrap()["should"] = Value::Null;
    w.list(&rows);
    assert!(!w.said().contains("what it should take"));
}

// A row that stood before is asked nothing until its sum moves, and a sum raised is a limit raised.
// Asserts BUILDER_STEP_WEIGHED.should_stated
#[test]
fn a_sum_raised_on_a_row_that_stood_wants_a_reader() {
    let w = World::new("steps-raised");
    let with = |should: f64, takes: f64| {
        let mut rows = w.rows();
        rows[0]["should"] = json!(should);
        rows[0]["takes"] = json!(takes);
        w.list(&rows);
    };
    // one with no sum yet names the task that is to give it, and is asked nothing
    let whole = w.rows();
    let mut bare = whole.clone();
    for f in ["should", "should_sum", "takes"] {
        bare[0][f] = Value::Null;
    }
    w.list(&bare);
    git(w.root(), &["commit", "-qam", "no sum"]);
    bare[0]["task"] = json!("S7");
    w.list(&bare);
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    w.list(&whole);
    git(w.root(), &["commit", "-qam", "a sum"]);
    with(0.4, 0.6);
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    with(0.4, 6.0);
    w.filed(&["names no open task"]);
    with(0.9, 0.6);
    w.filed(&["no reader has adopted"]);
}

// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_step_asked_through_a_function_of_the_recipe_is_read_as_one() {
    let w = World::new("steps-function");
    let through = "; q() { L7R=1 \"$$g\" \"$$@\"; }; q check extra --delta . || rc=1\n";
    w.put("Makefile", &(MAKEFILE.trim_end().to_owned() + through));
    w.filed(&["\"builder-checks: check extra\"", "has no row"]);
    // S1577's step, by a verb of another part of the gate, through a function whose body holds a `}` of its own, as the live recipe's does
    let through = "; r=1; q() { case $$1 in rust) a=$$r ;; esac; L7R=\"$${a:-1}\" \"$$g\" \"$$@\"; }; q measure event-log x; q reviews agent-sync || rc=1\n";
    w.put("Makefile", &(MAKEFILE.trim_end().to_owned() + through));
    w.filed(&["\"builder-checks: reviews agent-sync\"", "has no row"]);
    let by_path = "; \"$$top/scripts/gates/l7r-gate.sh\" selftest --all\n";
    w.put("Makefile", &(MAKEFILE.trim_end().to_owned() + by_path));
    w.filed(&["\"builder-checks: selftest\"", "has no row"]);
}

// Asserts BUILDER_STEP_WEIGHED.taken_out_stays_out
#[test]
fn a_step_the_gm_had_taken_out_runs_again_only_on_his_word() {
    let w = World::new("steps-out");
    w.put("Makefile", &MAKEFILE.replace("$(BUILDER_LINT)", "1"));
    w.refused(&["builder-checks: rust lint", "the GM had it taken out"]);
    // its row given back as any other, judged, but with no word of his
    let mut rows = w.rows();
    rows.last_mut().unwrap()["state"] = json!("in");
    w.list(&rows);
    w.ask(&["--judge", "builder-checks: rust lint", "adopt", "r1"]);
    w.refused(&["its row no longer says so"]);
    let mut rows = w.rows();
    rows.last_mut().unwrap()["returned"] = json!("the GM 2026-12-30: \"lint them again\"");
    w.list(&rows);
    w.ask(&["--judge", "builder-checks: rust lint", "adopt", "r1"]);
    assert_eq!(w.ask(&[]).code, 0, "{}", w.ask(&[]).stderr);
    // the row dropped, with the step
    w.put("Makefile", MAKEFILE);
    rows.pop();
    w.list(&rows);
    w.refused(&["its row no longer says so"]);
}

// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_builder_s_file_that_grew_or_names_a_new_command_is_filed() {
    let w = World::new("steps-told");
    w.put(
        "docs/instructions/builder/common.md",
        "First `make new-thing`.\n",
    );
    w.filed(&["make new-thing", "commands lack"]);
    w.put(
        "docs/instructions/builder/common.md",
        &"a rule\n".repeat(200),
    );
    w.filed(&["is 1400 bytes, and its row says 0"]);
    // a citation is no rule: with 1,200 bytes of them beside it the file is still 1,400
    let cited = "<!-- PROCESS: A_RULE.one -->\n".repeat(41) + &"a rule\n".repeat(200);
    w.put("docs/instructions/builder/common.md", &cited);
    w.filed(&["is 1400 bytes, and its row says 0"]);
    let mut rows = w.rows();
    rows[4]["bytes"] = json!(1400);
    w.list(&rows);
    w.filed(&["asks more than it did"]);
}

// What the size check, green, tells the change in `w`.
fn told(w: &World) -> String {
    let args = ["--base", "HEAD"].map(str::to_owned);
    let got = super::super::md_size::cli(&args, w.root());
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    got.stdout
}

// CHECK-3991 AND 4117 REPLAYED, small: a hand-in with a part no row names, a brief that names a new command, and a recipe with a new
// check. Each is told to the change that adds it, a step moved to another file is not, nor is what another change left.
// Asserts BUILDER_STEP_WEIGHED.own_page_told
#[test]
fn a_change_is_told_in_its_own_tree_of_a_step_or_an_ask_it_adds() {
    const HAND: &str = "rust/gate/crates/land_hand_in/src/hand_in";
    const BRIEF: &str = "rust/gate/crates/task_brief/src/builder_brief";
    let w = World::new("steps-own-ask");
    // a step moved from one file to a new one is no new step
    std::fs::remove_file(w.root().join(format!("{HAND}/turn.rs"))).unwrap();
    w.put(&format!("{HAND}/moved.rs"), "f.part(\"turn\", began);\n");
    assert_eq!(told(&w), "");
    w.put(&format!("{HAND}/rows.rs"), "f.part(\"rows\", began);\n");
    w.put(
        &format!("{BRIEF}/more.rs"),
        "\"first `make rule-history`\"\n",
    );
    w.put(
        "Makefile",
        &(MAKEFILE.trim_end().to_owned() + "; \"$$g\" check anew .\n"),
    );
    let said = told(&w);
    let want = "promotion files a task for it, or refuses a step taken out: \"builder-checks: check anew\" has no row; \"builder-done: part rows\" has no row; the brief names `make rule-history`, which its row lacks. Take";
    assert!(said.contains(want), "{said}");
    assert_eq!((w.wrong().0, w.wrong().1.len()), (0, 3));
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "another's steps"]);
    w.put(
        &format!("{HAND}/rows.rs"),
        "f.part(\"rows\", began); // reworded\n",
    );
    w.put(
        "Makefile",
        &(MAKEFILE.trim_end().to_owned() + "; \"$$g\" check anew ..\n"),
    );
    w.put(&format!("{BRIEF}/more.rs"), "\"now `make rule-history`\"\n");
    assert_eq!(told(&w), "", "what another left is no word to this change");
}

// A file the brief points to is told of where the change adds or grows it, and a step the GM had taken out where it runs again.
// Asserts BUILDER_STEP_WEIGHED.own_page_told
#[test]
fn a_change_is_told_of_a_file_it_points_builders_to_and_of_a_step_taken_out() {
    const BRIEF: &str = "rust/gate/crates/task_brief/src/builder_brief";
    let w = World::new("steps-own-point");
    w.put("docs/list.md", "short\n");
    w.put(&format!("{BRIEF}/more.rs"), "\"answer docs/list.md\"\n");
    let lint = MAKEFILE.replace(
        "$(if $(filter 1,$(BUILDER_LINT)),; \"$$g\" rust lint)",
        "; \"$$g\" rust lint",
    );
    w.put("Makefile", &lint);
    let said = told(&w);
    let want = "points_to lacks, \"docs/list.md\" (6 bytes)";
    assert!(said.contains(want), "{said}");
    let mut rows = w.rows();
    rows[3]["points_to"] = json!({"docs/list.md": 6});
    w.list(&rows);
    // a row covers it, and the base held the step behind its knob
    assert_eq!(told(&w), "");
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "the point"]);
    w.put("docs/list.md", &"a rule\n".repeat(150));
    assert!(told(&w).contains("\"docs/list.md\", now 1050 bytes, and its row says 6"));
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "another's growth"]);
    w.put("docs/list.md", &"a rule\n".repeat(149));
    assert_eq!(told(&w), "", "made smaller");
    w.put(
        "Makefile",
        "builder-checks:\n\t@g=scripts/gates/l7r-gate.sh; \"$$g\" rust format\n",
    );
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "no lint"]);
    w.put("Makefile", &lint);
    assert!(told(&w).contains("\"builder-checks: rust lint\" was taken out on the GM's word"));
    w.list(&rows[..3]);
    w.put(
        &format!("{BRIEF}/more.rs"),
        "\"answer docs/list.md with `make anew`\"\n",
    );
    // promotion says that the brief has no row
    assert!(!told(&w).contains("anew"));
}

// CHECK-4212 REPLAYED, small: a page past its row by what others left and this change added to. The size check tells the change of its own
// growth and its own new command, stays green, and says nothing of another's, of a page made smaller or of a list it cannot read.
// Asserts BUILDER_STEP_WEIGHED.own_page_told
#[test]
fn a_change_is_told_in_its_own_tree_of_a_page_it_took_past_its_row() {
    const PAGE: &str = "docs/instructions/builder/common.md";
    let w = World::new("steps-own-page");
    w.put("docs/other.md", &"a rule\n".repeat(200));
    w.put("docs/instructions/builder/new.md", "a page with no row\n");
    let said = told(&w);
    let want = "docs/instructions/builder/new.md is a new page every builder reads, with no row";
    assert!(said.contains(want) && said.lines().count() == 1, "{said}");
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "another's page"]);
    let (from, to) = ("docs/other.md", "docs/instructions/builder/other.md");
    git(w.root(), &["mv", from, to]);
    let said = told(&w);
    assert!(said.contains("other.md is a new page"), "{said}");
    git(w.root(), &["mv", to, from]);
    w.put(
        "docs/instructions/builder/new.md",
        "another's page, reworded\n",
    );
    assert_eq!(told(&w), "", "the page another added");
    w.put(PAGE, &"a rule\n".repeat(140));
    assert_eq!(told(&w), "", "980 bytes are within the 1,000 allowed");
    w.put(PAGE, &("a rule\n".repeat(150) + "Run `make new-thing`.\n"));
    let said = told(&w);
    let want = "says, and promotion files a task for it: cut 72 bytes, and name no `make new-thing`, or have the row judged\n";
    assert!(said.contains(PAGE) && said.ends_with(want), "{said}");
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "another's growth"]);
    w.put(PAGE, &("a rule\n".repeat(149) + "Run `make new-thing`.\n"));
    assert_eq!(told(&w), "", "what another left is no word to this change");
    w.put(PAGE, &("a rule\n".repeat(151) + "Run `make new-thing`.\n"));
    let said = told(&w);
    assert!(said.contains(": cut 79 bytes, or have"), "{said}");
    std::fs::remove_file(w.root().join(PAGE)).unwrap();
    assert_eq!(told(&w), "", "a page taken out tells no one anything");
    w.put(PAGE, &"a rule\n".repeat(200));
    w.put(LIST, "no list");
    assert_eq!(told(&w), "", "promotion says what is wrong with the list");
}

// R729 REPLAYED: a source of the brief writes a file and one line sends the builder to it. The file names no command, or did and had its name
// taken out, and is refused all the same, until a row that says so is adopted; then a new ask in it is refused, and a reworded one is not.
// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn an_ask_in_a_file_the_brief_points_to_is_a_step() {
    const RULE: &str = "rust/gate/crates/task_brief/src/builder_brief/rule.rs";
    let w = World::new("steps-pointed");
    let source = |said: &str| {
        format!("// a comment of docs/none.md\nfn line() {{ let a = \"{said}\"; std::fs::write(f, a); }}\n#[cfg(test)]\nmod tests {{ \"docs/test.md\" }}\n")
    };
    w.put(RULE, &source("Before any other edit, find the rule."));
    w.filed(&["points_to lacks, \"rule.rs\" (33 letters)"]);
    let mut rows = w.rows();
    rows[3]["points_to"] = json!({"rule.rs": 33});
    w.list(&rows);
    // a base from before the field says nothing of what stood
    assert_eq!(w.ask(&[]).code, 0);
    git(w.root(), &["add", "-A"]);
    git(w.root(), &["commit", "-qm", "the field"]);
    w.put(RULE, &source("Before every other edit, find the rule."));
    assert_eq!(w.ask(&[]).code, 0);
    // the words may stand in a module under it
    w.put(
        "rust/gate/crates/task_brief/src/builder_brief/rule/more.rs",
        &format!("\"{}\"", "ask".repeat(80)),
    );
    w.filed(&["\"rule.rs\", now 277 letters, and its row says 33"]);
    rows[3]["points_to"] = json!({"rule.rs": 277});
    w.list(&rows);
    w.filed(&["\"brief\" is new or asks more than it did"]);
    assert_eq!(w.ask(&["--judge", "brief", "adopt", "r"]).code, 0);
    assert_eq!(w.ask(&[]).code, 0);
}

// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_document_the_brief_names_is_a_step_and_a_procedure_s_is_not() {
    let w = World::new("steps-named");
    let brief = "rust/gate/crates/task_brief/src/builder_brief";
    w.put(
        &format!("{brief}/procedure.rs"),
        "\"read docs/kind.md whole\"\n",
    );
    w.put(
        &format!("{brief}/more.rs"),
        "\"as docs/instructions/builder/common.md says\"\n",
    );
    assert_eq!(w.ask(&[]).code, 0);
    w.put("docs/list.md", "short\n");
    w.put(&format!("{brief}/more.rs"), "\"answer docs/list.md.\"\n");
    w.filed(&["points_to lacks, \"docs/list.md\" (6 bytes)"]);
    let mut rows = w.rows();
    rows[3]["points_to"] = json!({"docs/list.md": 6});
    w.list(&rows);
    assert_eq!(w.ask(&[]).code, 0);
    w.put("docs/list.md", &"a rule\n".repeat(200));
    w.filed(&["\"docs/list.md\", now 1400 bytes, and its row says 6"]);
}

// CHECK-4134 REPLAYED: the builders' files moved to another folder. Rows that still name the old one and rows that name the new both
// stand, unjudged and with no second row owed; a file that grew in the move is refused as anywhere, and a folder left empty is no green.
// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_file_moved_with_its_text_is_the_same_step() {
    let w = World::new("steps-moved");
    let mut rows = w.rows();
    let (new, old) = ("read: docs/instructions/", "read: scripts/container/");
    let mut moved = 0;
    for r in &mut rows {
        let name = r["step"].as_str().unwrap().to_owned();
        if name.starts_with(new) {
            r["step"] = json!(name.replace(new, old));
            moved += 1;
        }
    }
    assert_eq!(moved, 2);
    w.list(&rows);
    let got = w.ask(&[]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(!got.stdout.contains("no longer runs"), "{}", got.stdout);
    let mut twice = rows.clone();
    twice.push(answered("read: docs/instructions/builder/common.md", 0.0));
    w.list(&twice);
    w.filed(&["has two rows"]);
    w.list(&rows);
    let second = "docs/instructions/builder/more/common.md";
    w.put(second, "short\n");
    w.filed(&["a second file of its name"]);
    std::fs::remove_file(w.root().join(second)).unwrap();
    w.put(
        "docs/instructions/builder/common.md",
        &"a rule\n".repeat(200),
    );
    w.filed(&["is 1400 bytes, and its row says 0"]);
    std::fs::remove_file(w.root().join("docs/instructions/builder/common.md")).unwrap();
    let empty = w.ask(&[]);
    assert_eq!(empty.code, 1);
    assert!(
        empty.stderr.contains("no file a builder reads"),
        "{}",
        empty.stderr
    );
}

// Asserts BUILDER_STEP_WEIGHED.waits_apart
#[test]
fn a_step_said_to_run_beside_the_work_shows_it_and_is_told_of_as_such() {
    let w = World::new("steps-beside");
    let mut rows = w.rows();
    rows[0]["waited"] = json!("parallel");
    w.list(&rows);
    let bare = w.said();
    assert!(bare.contains("does not say its shown"), "{bare}");
    // a changed answer is judged again
    assert!(bare.contains("no reader has adopted"), "{bare}");
    rows[0]["shown"] = json!("s");
    w.list(&rows);
    w.ask(&["--judge", "builder-checks: rust format", "adopt", "r1"]);
    assert_eq!(w.ask(&[]).code, 0);
    let long = phase("2026-12-22", "builder-checks", "format", 20);
    w.put(".git/l7r-events/516-x.jsonl", &long);
    let sample = json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 60e9}});
    w.put(
        ".git/l7r-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let told = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    let want = "(parallel) took 1200.0 s a run, stated 60.0 (20 min over 1 runs) and 10.000 GB-min a run, stated 0.000 (10 GB-min over 1 runs)";
    assert!(told.contains(want), "{told}");
    rows[0]["waited"] = json!("perhaps");
    w.list(&rows);
    let said = w.said();
    assert!(said.contains("does not say its waited"), "{said}");
}

// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_row_must_say_all_it_is_asked_once_and_an_idle_one_is_only_noted() {
    let w = World::new("steps-rows");
    let mut rows = w.rows();
    rows[0]["catches"] = json!(" ");
    rows[0]["minutes_day"] = json!("ten");
    rows[0]["gb_min_day"] = json!(null);
    w.list(&rows);
    w.filed(&["does not say its catches, minutes_day (a number), gb_min_day (a number)"]);
    let mut rows = w.rows();
    rows[0] = rows[1].clone();
    w.list(&rows);
    let twice = w.said();
    let want = "\"builder-done: apply\" has two rows";
    assert!(twice.contains(want), "{twice}");
    w.put("rust/gate/crates/land_hand_in/src/hand_in/turn.rs", "");
    git(w.root(), &["checkout", "-q", "--", LIST]);
    let noted = w.ask(&[]);
    assert_eq!(noted.code, 0);
    assert!(
        noted
            .stdout
            .contains("\"builder-done: part turn\" is listed and no longer runs"),
        "{}",
        noted.stdout
    );
}

#[test]
fn what_cannot_be_read_is_refused() {
    let w = World::new("steps-unread");
    assert_eq!(cli(&[]).code, 2);
    assert!(w
        .ask(&["--judge", "no such", "adopt", "r"])
        .stderr
        .contains("has no row"));
    w.put("rust/gate/crates/land_hand_in/src/hand_in.rs", "");
    w.put("rust/gate/crates/land_hand_in/src/hand_in/turn.rs", "");
    assert!(w.ask(&[]).stderr.contains("no step was found"));
    w.put("Makefile", "other:\n");
    assert!(w.ask(&[]).stderr.contains("make -n builder-checks failed"));
    w.put(LIST, "{}");
    assert!(w.ask(&[]).stderr.contains("is not {"));
    std::fs::remove_file(w.root().join(LIST)).unwrap();
    assert!(w
        .ask(&["--daily"])
        .stderr
        .contains("the day's costs were not read"));
    let nowhere = TempDir::new("steps-nowhere");
    assert!(cost::common(nowhere.path())
        .unwrap_err()
        .contains("in no git repository"));
}

// A log's line: a step of `make`, `mins` long, ending at 10:30 on `day`.
fn phase(day: &str, make: &str, step: &str, mins: u32) -> String {
    let from = 30 - mins;
    json!({"ev": "Phase", "step": step, "make": make, "task": "T07", "t0": format!("{day}T10:{from:02}:00.000Z"), "t1": format!("{day}T10:30:00.000Z")}).to_string()
}

// A hand-in's every apply writes a record under the step's own name, and so nearly every hand-in seemed to carry.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn the_record_of_an_apply_is_no_carry_of_the_day() {
    let w = World::new("steps-overlap");
    let day = "2026-12-22";
    let of = |src: &str, mins| {
        let line = phase(day, "builder-done", "carry", mins);
        line.replacen('{', &format!("{{\"src\":\"{src}\","), 1)
    };
    let log = [of("overlap", 7), of("hand-in", 2)];
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let took = cost::day(&w.root().join(".git"), day, &BTreeSet::new());
    let carry = &took["builder-done:carry"];
    assert_eq!((carry.times, carry.min), (1, 2.0));
}

// The session was told each day of the compiler cache's server and of a check inside a hand-in's step, as steps that no row names.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn the_server_and_what_runs_inside_another_step_are_no_steps_of_the_day() {
    let w = World::new("steps-inside");
    let day = "2026-12-22";
    let log = [
        phase(day, "builder-checks", "shared-build", 20),
        phase(day, "builder-done", "check:process-idents", 4),
        phase(day, "builder-checks", "check:process-idents", 3),
        phase(day, "builder-done", "write:lists", 5),
    ];
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let took = cost::day(&w.root().join(".git"), day, &BTreeSet::new());
    let named: Vec<&str> = took.keys().map(String::as_str).collect();
    assert_eq!(
        named,
        [
            "builder-checks:check:process-idents",
            "builder-done:write:lists"
        ]
    );
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_day_s_steps_past_twice_their_stated_minutes_are_told_once_to_the_session() {
    let w = World::new("steps-cost");
    let day = "2026-12-22";
    let log = [
        phase(day, "builder-checks", "format", 20),
        phase(day, "builder-done", "unheard", 2),
        phase("2026-12-21", "builder-checks", "format", 20),
        phase(day, "land", "gate", 20),
        "{\"ev\":\"Other\",\"note\":\"\\\"Phase\\\" builder-done\",\"t1\":\"2026-12-22\"}"
            .to_owned(),
    ];
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let sample =
        json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 6e9, "516 T0": 9e9}});
    w.put(
        ".git/l7r-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let took = cost::day(&w.root().join(".git"), day, &BTreeSet::new());
    assert_eq!(took.len(), 2, "{took:?}");
    assert_eq!(
        took["builder-checks:format"],
        cost::Took {
            min: 20.0,
            gb_min: 1.0,
            times: 1
        }
    );
    let table = w.ask(&["--cost", day]).stdout;
    let first = table.lines().next().unwrap();
    let listed = first.contains("20.0 min") && first.ends_with("builder-checks: rust format");
    assert!(listed, "{table}");
    assert!(table.contains("unlisted"), "{table}");
    // a day's minutes stand under the machine's load of that day, which this one's samples do not hold
    let load = "The machine before: not on record; now: not on record";
    assert!(table.contains(load), "{table}");

    let now = "2026-12-23T09:00:00Z";
    let told = daily(w.root(), now);
    assert_eq!(told.code, 0, "{}", told.stderr);
    assert!(told.stdout.contains("\"builder-checks: rust format\" (blocking) took 1200.0 s a run, stated 60.0 (20 min over 1 runs); the log holds steps no row names: builder-done:unheard"), "{}", told.stdout);
    let owed =
        std::fs::read_to_string(l7r_lane::lane_log::write::path(&w.root().join(".git"))).unwrap();
    let named = owed.contains("\"owed\"") && owed.contains("builder-steps");
    assert!(named, "{owed}");
    // the same day again: nothing more is told
    assert!(!daily(w.root(), now).stdout.contains("took"));
    assert_eq!(
        std::fs::read_to_string(w.lane().join("builder-steps-cost.jsonl"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    // a day with nothing over is kept and tells nothing, and a red check still tells its day
    w.put("Makefile", &MAKEFILE.replace("$(BUILDER_LINT)", "1"));
    let next = daily(w.root(), "2026-12-25T09:00:00Z");
    assert_eq!(next.code, 1);
    assert!(!next.stderr.contains("took"), "{}", next.stderr);
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_command_builders_are_told_of_is_timed_by_their_calls_alone() {
    let w = World::new("steps-calls");
    let call = |sid: &str, make: &str, id: &str, ms: u64| {
        json!({"t": "2026-12-22T10:30:00.000Z", "sid": sid, "ev": "PostToolUse", "id": id, "make": make, "ms": ms}).to_string()
    };
    let mut held =
        serde_json::from_str::<serde_json::Value>(&phase("2026-12-22", "builder-done", "apply", 1))
            .unwrap();
    held["sid"] = json!("a");
    let log = [
        held.to_string(),
        call("a", "builder-done", "1", 1000),
        call("a", "decide", "2", 600_000),
        // moved to the background at two minutes, ended after twenty
        call("a", "decide", "3", 120_000),
        json!({"t": "2026-12-22T10:48:00.000Z", "ev": "BgEnd", "id": "3", "make": "decide", "t0": "2026-12-22T10:28:00.000Z"}).to_string(),
        call("a", "tiers", "4", 60_000),
        call("a", "untold", "5", 900_000),
        // no builder: it called neither command
        call("b", "decide", "6", 900_000),
    ];
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let sample = json!({"utc": "2026-12-22T10:25:00Z", "tree_pss": {"516 T07": 6e9}});
    w.put(
        ".git/l7r-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let mut rows = w.rows();
    rows[4]["commands"] = json!(["decide", "tiers", "builder-done"]);
    w.list(&rows);
    let told: BTreeSet<String> = ["decide", "tiers"].map(str::to_owned).into();
    let took = cost::day(&w.root().join(".git"), "2026-12-22", &told);
    let decide = cost::Took {
        min: 30.0,
        gb_min: 1.0,
        times: 2,
    };
    assert_eq!(took["make decide"], decide);
    assert_eq!(took.len(), 3, "{took:?}");
    // told beside the task asked for the changed row, which no reader has adopted
    let said = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    let named = said.contains("no row names: builder-done:apply, make decide - for each");
    assert!(named, "{said}");
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_step_past_twice_its_memory_alone_is_told_of() {
    let w = World::new("steps-memory");
    let mut rows = w.rows();
    rows[0]["minutes_day"] = json!(20);
    w.list(&rows);
    let long = phase("2026-12-22", "builder-checks", "format", 20);
    w.put(".git/l7r-events/516-x.jsonl", &long);
    let sample = json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 60e9}});
    w.put(
        ".git/l7r-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let said = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    let told = said.contains(
        "rust format\" (blocking) took 10.000 GB-min a run, stated 0.000 (10 GB-min over 1 runs)",
    );
    assert!(told, "{said}");
}

// The day's telling of a world whose one logged row says `row`, over `runs` lines of `mins` minutes each on `day`.
fn told_on(w: &World, day: u32, runs: usize, mins: u32) -> String {
    let date = format!("2026-12-{day}");
    let log = vec![phase(&date, "builder-checks", "format", mins); runs];
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let next = format!("2026-12-{}T09:00:00Z", day + 1);
    let got = daily(w.root(), &next);
    got.stdout + &got.stderr
}

// 2026-12-26 REPLAYED, small: `make rust-test` ran three times as often as on the day its row was stated from, each run cheaper, and was told
// of as past its cost day after day. A day of more runs is said once, and again only where it has doubled since; a dearer run every day.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_busier_day_is_said_once_and_a_dearer_run_each_day() {
    let w = World::new("steps-busier");
    let mut rows = w.rows();
    rows[0]["minutes_day"] = json!(20);
    rows[0]["runs_day"] = json!(10);
    w.list(&rows);
    // more runs, and what they cost together under the bar of a growth worth saying
    assert!(!told_on(&w, 10, 30, 2).contains("lane: builders' steps"));
    let more = told_on(&w, 11, 45, 2);
    let said = "no dearer a run but run more often, said once: \"builder-checks: rust format\" (blocking) 90 min over 45 runs, stated 20 over 10";
    assert!(more.contains(said), "{more}");
    assert!(!more.contains(") took "), "{more}");
    assert!(!told_on(&w, 12, 50, 2).contains("lane: builders' steps"));
    assert!(told_on(&w, 13, 95, 2).contains("190 min over 95 runs"));
    let lately = w.ask(&["--cost", "told"]).stdout;
    assert!(lately.contains("RUNNING 0 step(s)"), "{lately}");
    for day in [14, 15, 16] {
        let said = told_on(&w, day, 10, 5);
        let dearer = "took 300.0 s a run, stated 120.0 (50 min over 10 runs)";
        assert!(said.contains(dearer), "{said}");
    }
    let lately = w.ask(&["--cost", "told"]).stdout;
    assert!(lately.contains("RUNNING 1 step(s) dearer a run on each of the last 3 days told: builder-checks: rust format\nUNNAMED 0 "), "{lately}");
    assert!(lately.contains("TOLD 7 day(s)"), "{lately}");
}

// A part named beside the step's own line would count as a run of it, and so hide a run grown dear.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_step_s_runs_are_the_lines_of_its_own_name() {
    let w = World::new("steps-own-line");
    let mut rows = w.rows();
    rows[0]["logged"] = json!(["builder-checks:format", "builder-checks:part"]);
    w.list(&rows);
    let day = "2026-12-22";
    let mut log = vec![phase(day, "builder-checks", "part", 0); 20];
    log.push(phase(day, "builder-checks", "format", 20));
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let said = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    assert!(said.contains("(20 min over 1 runs)"), "{said}");
    // the step's own line gone, its part goes on: one run is taken, not a division by none
    w.put(
        ".git/l7r-events/516-x.jsonl",
        &phase("2026-12-23", "builder-checks", "part", 20),
    );
    let said = daily(w.root(), "2026-12-24T09:00:00Z").stdout;
    assert!(said.contains("took 1200.0 s a run"), "{said}");
}

// `builder-done: tick` was stated at 166.5 minutes for 94.4: its three parts' lines lie inside its own, and were added to it.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_part_inside_a_step_s_own_line_is_not_counted_twice() {
    let w = World::new("steps-inside-whole");
    let mut rows = w.rows();
    rows[0]["logged"] = json!([
        "builder-checks:format",
        "builder-checks:format:part",
        "builder-checks:formatted"
    ]);
    w.list(&rows);
    let log = ["format", "format:part", "formatted"]
        .map(|s| phase("2026-12-22", "builder-checks", s, 10));
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let table = w.ask(&["--cost", "2026-12-22"]).stdout;
    let own = "20.0 min       1.0 stated";
    assert!(table.lines().any(|l| l.contains(own)), "{table}");
    // the part has a row all the same
    assert!(!table.contains("unlisted"), "{table}");
}

// A command one builder in many runs to measure was told of as a step with no row; it is printed as a reading and told of never, and one
// that no row calls a reading still is.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_reading_is_told_apart_from_a_step_with_no_row() {
    let w = World::new("steps-reading");
    let mut rows = w.rows();
    rows[3]["commands"] = json!(["builder-done", "census", "tiers"]);
    rows[3]["readings"] = json!(["census"]);
    w.list(&rows);
    let call = |make: &str| {
        json!({"t": "2026-12-22T10:30:00.000Z", "sid": "a", "ev": "PostToolUse", "id": make, "make": make, "ms": 600_000}).to_string()
    };
    let log = ["builder-done", "census", "tiers"].map(call);
    w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
    let table = w.ask(&["--cost", "2026-12-22"]).stdout;
    let line = |of: &str| {
        let mut each = table.lines();
        each.find(|l| l.ends_with(of)).unwrap_or_default()
    };
    assert!(line("make census").contains("a reading"), "{table}");
    assert!(line("make tiers").contains("unlisted"), "{table}");
    let got = daily(w.root(), "2026-12-23T09:00:00Z");
    let said = got.stdout + &got.stderr;
    assert!(said.contains("no row names: make tiers - for"), "{said}");
}

// 2026-12-27 REPLAYED, small: the machine slept 47 minutes under a pick of the tests, which was told of as a step of 47 minutes. A step's own
// line says what it slept, whatever the sampler did meanwhile; a call's does not, and is read from the sampler's gap.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn the_time_the_machine_slept_is_no_step_s() {
    let w = World::new("steps-slept");
    let day = "2026-12-22";
    let samples = ["10:00:00", "10:05:00", "10:25:00", "10:29:00"]
        .map(|t| json!({"utc": format!("{day}T{t}Z"), "tree_pss": {}}).to_string());
    w.put(
        ".git/l7r-events/samples/mem-samples.jsonl",
        &samples.join("\n"),
    );
    let call = |make: &str, ms: u64| {
        json!({"t": format!("{day}T10:30:00.000Z"), "sid": "a", "ev": "PostToolUse", "id": make, "make": make, "ms": ms}).to_string()
    };
    let step = phase(day, "builder-checks", "format", 28);
    let slept = step.replacen('{', "{\"asleep\":1200,", 1);
    let calls = [call("builder-done", 1000), call("decide", 28 * 60_000)];
    let took = |log: &[&str], of: &str| {
        w.put(".git/l7r-events/516-x.jsonl", &log.join("\n"));
        let told: BTreeSet<String> = ["decide".to_owned()].into();
        cost::day(&w.root().join(".git"), day, &told)[of].min
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(near(took(&[&slept], "builder-checks:format"), 8.0));
    assert!(near(took(&[&step], "builder-checks:format"), 28.0));
    let own = [calls[0].as_str(), &calls[1]];
    assert!(near(took(&own, "make decide"), 8.0));
    // a sampler that stopped while steps went on ending is no sleep
    let other = phase(day, "land", "gate", 1).replace("10:30:00", "10:15:00");
    let busy = [own[0], own[1], &other];
    assert!(near(took(&busy, "make decide"), 28.0));
}

// A refused row may not state more, and three said 0 GB-min of steps that hold some: each busy day told of them. An adopted row states its own.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_refused_step_is_held_against_the_memory_it_says_was_measured() {
    let w = World::new("steps-refused");
    let mut rows = w.rows();
    rows[0]["minutes_day"] = json!(20);
    rows[0]["gb_min_measured"] = json!(8);
    let long = phase("2026-12-22", "builder-checks", "format", 20);
    w.put(".git/l7r-events/516-x.jsonl", &long);
    let sample = json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 60e9}});
    w.put(
        ".git/l7r-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let told = |rows: &[Value]| {
        w.list(rows);
        let _ = std::fs::remove_file(w.lane().join("builder-steps-cost.jsonl"));
        let got = daily(w.root(), "2026-12-23T09:00:00Z");
        (got.stdout + &got.stderr).contains("GB-min a run")
    };
    rows[0]["judged"] = json!({"verdict": "adopt"});
    assert!(told(&rows));
    rows[0]["judged"] = json!({"verdict": "refuse"});
    assert!(!told(&rows));
}

// Without its runs a row can only be compared by sums, and a lower count of runs would raise what a run may cost unseen.
// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_logged_row_states_its_runs_and_a_dearer_run_wants_a_reader() {
    let w = World::new("steps-runs");
    let mut rows = w.rows();
    rows[0]["runs_day"] = json!(0);
    w.list(&rows);
    let got = w.said();
    assert!(got.contains("does not say its runs_day"), "{got}");
    rows[0]["runs_day"] = json!(2);
    w.list(&rows);
    assert_eq!(w.ask(&[]).code, 0);
    rows[0]["runs_day"] = json!(0.5);
    w.list(&rows);
    w.filed(&["rust format", "no reader has adopted"]);
}
mod reader_out;
