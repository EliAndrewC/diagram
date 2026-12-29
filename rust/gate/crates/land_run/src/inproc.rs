// What the landing asks of other crates in its own process: the review ledger's owed rows, the active task's hold, and the
// claims' commands, scope split and checks in flight. They stand behind one trait so that the landing's tests can hand in answers
// a scratch tree cannot give, such as a claims round or a ledger pass. Each real answer is the function the command runs, so the
// reply and the usage line are the command's.

use std::path::Path;

use l7r_project::listed::LANDING;

use crate::Reply;

// The landing's in-process questions.
pub(super) trait Inproc {
    // `l7r-gate claims <args>`.
    fn claims(&self, args: &[String]) -> Reply;
    // `l7r-gate reviews ledger-owed <args>`, run from `root`.
    fn ledger(&self, args: &[String], root: &Path) -> Reply;
    // PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
    // `l7r-gate open-features --holding <dir>`, the landing's tasks in `L7R_LAND_TICKS`, run from `root`.
    fn holding(&self, dir: &str, ticks: &str, root: &Path) -> Reply;
    // What the program `name` that the project lists for a landing prints, given `input`; "" where it lists none.
    fn told(&self, root: &Path, name: &str, input: &str) -> Result<String, String>;
    // The claims bundles in flight.
    fn in_flight(&self, root: &Path) -> Result<Vec<String>, String>;
    // The open findings a Rust stage's landing answers for, and the rest.
    fn scope_split(
        &self,
        root: &Path,
        report: &str,
        changed: &[String],
        seam: &[String],
    ) -> Result<(Vec<String>, Vec<String>), String>;
}

// The functions the commands themselves run; `home` is the landing's `HOME`, whose transcripts the ledger prices its passes from.
#[derive(Default)]
pub(super) struct Real {
    pub home: String,
}

impl Inproc for Real {
    fn claims(&self, args: &[String]) -> Reply {
        l7r_gate_claims::claims::cli(args)
    }

    fn ledger(&self, args: &[String], root: &Path) -> Reply {
        use l7r_gate_review_ledger::reviews::ledger_passes::{cli, Env};
        cli(args, &Env::in_tree(root, &self.home))
    }

    fn holding(&self, dir: &str, ticks: &str, root: &Path) -> Reply {
        l7r_gate_cohort::open_features::holding_reply(dir, ticks, root)
    }

    // PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
    fn told(&self, root: &Path, name: &str, input: &str) -> Result<String, String> {
        let said = l7r_os::listed::told(root, (LANDING, name), input)?;
        Ok(said.unwrap_or_default())
    }

    fn in_flight(&self, root: &Path) -> Result<Vec<String>, String> {
        l7r_gate_claims::claims::flight_live(root)
    }

    fn scope_split(
        &self,
        root: &Path,
        report: &str,
        changed: &[String],
        seam: &[String],
    ) -> Result<(Vec<String>, Vec<String>), String> {
        l7r_gate_claims::claims::scope_split(root, report, changed, seam)
    }
}

#[cfg(test)]
pub mod tests {
    use super::{Inproc, Real};
    use l7r_gate_core::ci::fixtures::put;
    use l7r_gate_land_base::testkit::held::bare as repo;

    // Each real answer is its command's, on a scratch tree with no claims, no ledger row owed and no active task.
    #[test]
    fn each_real_answer_is_its_port_s() {
        let dir = repo("inproc-real");
        // the scratch tree is the coordinator's tree the pool's registry names
        crate::testkit::coordinator(&dir);
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            Real::default()
                .claims(&args(&["--root", &dir.to_string_lossy(), "nope"]))
                .code,
            2
        );
        put(&dir, ".tooling/logs/review-ledger.md", "| a |\n");
        let ledger = dir
            .join(".tooling/logs/review-ledger.md")
            .to_string_lossy()
            .into_owned();
        assert_eq!(
            Real::default()
                .ledger(&args(&["--ledger", &ledger]), &dir)
                .code,
            0
        );
        l7r_gate_core::ci::fixtures::tasks(&dir, "specs/open/features/1-x", &["T1 a"]);
        let held = Real::default().holding(
            &dir.join("specs/open/features/1-x").to_string_lossy(),
            "",
            &dir,
        );
        assert_eq!((held.code, held.stdout.as_str()), (0, ""));
        assert_eq!(Real::default().in_flight(&dir), Ok(Vec::new()));
        let _ = Real::default().scope_split(&dir, "", &[], &[]);
    }

    // What the project's listed program says of a landing, "" where it lists none; one that fails stops the landing, and is never read
    // as no engine code changed.
    // Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
    #[test]
    fn a_listed_program_is_given_its_input_and_one_that_fails_is_an_error() {
        let dir = repo("inproc-told");
        let told = || Real::default().told(&dir, "engine-files", "a.rs\nb.md\n");
        assert_eq!(told(), Ok(String::new()));
        let line = format!("engine-files = \"sh {}/asked.sh\"\n", dir.display());
        put(&dir, ".settings/project/landing.toml", &line);
        put(&dir, "asked.sh", "grep rs\n");
        assert_eq!(told(), Ok("a.rs".to_owned()));
        put(&dir, "asked.sh", "echo no such file >&2; exit 1\n");
        let why = told().unwrap_err();
        let held = why.starts_with("the project's `engine-files`")
            && why.ends_with("failed: no such file");
        assert!(held, "{why}");
    }

    // A pass's logged cost is counted again from its agent's transcript under the landing's own home, never the process's.
    #[test]
    fn the_ledger_prices_a_pass_from_the_landing_s_home() {
        let dir = repo("inproc-home");
        let pass = serde_json::json!({"date": "2026-11-01", "check": "quote-check", "agent": "own-home", "subject": "s", "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
        put(&dir, ".git/check-passes.jsonl", &format!("{pass}\n"));
        // a ledger with no row of the pass: where there is none, the run writes nothing
        put(&dir, "ledger.md", "| a |\n");
        let at = "home/.claude/projects/p/s/subagents/agent-own-home.jsonl";
        put(&dir, at, "{\"timestamp\": \"2026-11-01T00:00:00Z\", \"message\": {\"role\": \"user\", \"content\": \"go\"}}\n{\"requestId\": \"r\", \"timestamp\": \"2026-11-01T00:00:42Z\", \"message\": {\"usage\": {\"input_tokens\": 1000, \"output_tokens\": 500}, \"content\": [{\"type\": \"text\", \"text\": \"ok\"}]}}\n");
        let real = Real {
            home: dir.join("home").display().to_string(),
        };
        let ledger = dir.join("ledger.md").display().to_string();
        let args = ["--ledger", &ledger, "--write", "w"].map(str::to_owned);
        let said = real.ledger(&args, &dir);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let rows = std::fs::read_to_string(&ledger).unwrap();
        assert!(rows.contains("| 42 s |"), "{rows}");
    }

    // A claims round dispatched from a builder's pool tree is seen in flight by a landing asked from another tree of the same
    // clone: `make claims-bundle` marks it under its own tree's `git rev-parse --git-common-dir` (`claims/flight.rs`'s `dir`),
    // which every linked worktree shares. Catches a mark kept in a worktree's private `--git-dir`, which the lane's tree would
    // not see. A separate clone sees none.
    #[test]
    fn a_claims_round_marked_in_a_builder_s_tree_is_in_flight_from_the_lane_s_tree() {
        use l7r_gate_core::ci::fixtures::git;
        let dir = repo("inproc-flight");
        put(&dir, "a", "a\n");
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-qm", "base"]);
        let builder = dir.join("pool-tree");
        let lane = dir.join("lane-tree");
        for tree in [&builder, &lane] {
            git(
                &dir,
                &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
            );
        }
        let common = std::path::PathBuf::from(git(
            &builder,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        ));
        let marks = common.join("claims-in-flight");
        std::fs::create_dir_all(&marks).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let mark = format!("{{\"bundle\": \"/tmp/l7r-claims/t05\", \"at\": {now}}}");
        std::fs::write(marks.join("0123456789abcdef.json"), mark).unwrap();
        let seen = Ok(vec!["/tmp/l7r-claims/t05".to_owned()]);
        assert_eq!(Real::default().in_flight(&lane), seen);
        assert_eq!(Real::default().in_flight(&dir), seen);
        let other = repo("inproc-flight-other");
        assert_eq!(Real::default().in_flight(&other), Ok(Vec::new()));
    }

    // The first pass's own ask (`cheap.rs`'s `--refuse --landing --tasks`), through the real ledger, lands past a record pass of
    // another started task (449-x T2, named by its bundle) and still refuses one naming the landing's own T1.
    #[test]
    fn the_first_pass_leaves_another_started_task_s_record_pass_and_refuses_its_own() {
        let dir = repo("inproc-t157");
        let root = dir.to_path_buf();
        put(&dir, ".tooling/logs/review-ledger.md", "| a |\n");
        l7r_gate_core::ci::fixtures::tasks(
            &dir,
            "specs/open/features/449-x",
            &["T1 one", "T2 two"],
        );
        let starts = ["T1", "T2"].map(|t| format!("{{\"feature\": \"449-x\", \"task\": \"{t}\", \"utc\": \"2026-11-22T16:16:21Z\"}}\n"));
        put(&dir, ".git/task-starts.jsonl", &starts.concat());
        let line = |agent: &str, subject: &str| {
            format!("{{\"date\": \"2026-11-22\", \"check\": \"quote-check\", \"subject\": \"{subject}\", \"agent\": \"{agent}\", \"segment\": 0, \"wall\": \"5 s\", \"tokens\": \"1k in (0k cached) / 0.5k out\"}}\n")
        };
        let other = line(
            "o1",
            "Run quote-check on the bundle /tmp/l7r-check/q-0229-quote-check-t2/MANIFEST.md",
        );
        put(&dir, "passes.jsonl", &other);
        let (log, ledger) = (
            root.join("passes.jsonl"),
            root.join(".tooling/logs/review-ledger.md"),
        );
        let (log, ledger, none) = (
            log.to_string_lossy(),
            ledger.to_string_lossy(),
            root.join("no-transcripts"),
        );
        let none = none.to_string_lossy();
        let ask = |tasks: &str| {
            let words = [
                "--log",
                &log,
                "--transcripts",
                &none,
                "--ledger",
                &ledger,
                "--refuse",
                "--landing",
                "449-x",
                "--tasks",
                tasks,
            ];
            Real::default().ledger(&words.map(str::to_owned), &root)
        };
        let left = ask("T1");
        let (code, owed) = (left.code, left.stderr.contains("| ? |"));
        assert_eq!((code, owed), (0, false));
        assert!(left.stdout.contains("449-x T2"), "{}", left.stdout);
        let own = line("m1", "449 T1 quote-check of the landing's own page");
        put(&dir, "passes.jsonl", &[other, own].concat());
        let refused = ask("T1");
        let (code, owed) = (refused.code, refused.stderr.contains("449 T1 quote-check"));
        assert_eq!((code, owed), (1, true));
    }
}
