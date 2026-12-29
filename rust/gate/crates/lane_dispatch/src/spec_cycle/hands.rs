// The cycle's real hands: agents started headless and read from their transcripts, the guard on a round asked as a session's dispatch
// asks it, and `make` and git run in the cycle's own tree.
//
// A headless agent fires no `PreToolUse` of the Agent tool and no `SubagentStop`. So the guard that counts a review's rounds and gives a
// later one its diff is handed the call here (`review_round_hooks`), with each verdict kept where it looks for the last one; and the
// pass is logged here, for the ledger.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_check_rounds::checks::passes;
use karo_gate_core::Reply;
use karo_gate_wait_reply::wait_reply::{await_new_reply, STEP};
use karo_lane_facts::agent::lives;
use karo_os::signal::{send, Target, SIGTERM};
use karo_os::tool::{ask as asked, ask_command};
use karo_os::uuid::uuid4;
use karo_records::ledger::cost::session_transcript;
use serde_json::{json, Value};

use super::sweep::marker;
use super::{ask, clause, run, Hands, Said, Start, REVIEWER};
use crate::dispatch::{self, account::Chosen};

// How long an agent's transcript may stand unchanged before it is taken to have ended with no reply: past any check a reviewer runs.
// PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept
const SILENT: Duration = Duration::from_secs(45 * 60);
// How long an agent's process may outlive its reply before it is ended: a Stop hook can hold one open for hours.
// PROCESS: GUESS
const GRACE: Duration = Duration::from_secs(30);
// What an agent that ended its turn with no reply in form is resumed with, once: a headless session is not woken by its own background work.
const NUDGE: &str = "Your last message was not your final reply. Finish what is left, wait for it in this turn, and end with the reply in the form your instructions give.";

// The real hands of a cycle in `tree`.
pub struct Real<'a> {
    pub common: &'a Path,
    pub env: &'a (dyn Fn(&str) -> Option<String> + Sync),
    pub tree: &'a Path,
    pub feature: &'a str,
    // The cycle's own directory: its replies, and what the guard reads.
    pub dir: PathBuf,
    pub program: String,
    // [`SILENT`] and [`GRACE`], which a test shortens.
    pub silent: Duration,
    pub grace: Duration,
}

impl Real<'_> {
    fn projects(&self) -> PathBuf {
        Path::new(&(self.env)("HOME").unwrap_or_default()).join(".claude/projects")
    }

    // The command of `agent`'s session `id`, new or resumed; its prompt goes by its stdin, since a verdict can pass one argument's length.
    fn command(&self, agent: &str, id: &str, new: bool) -> Vec<String> {
        let session = if new { "--session-id" } else { "--resume" };
        let words = [
            &*self.program,
            "-p",
            "--agent",
            agent,
            session,
            id,
            "--permission-mode",
            "bypassPermissions",
        ];
        let mut cmd = words.map(str::to_owned).to_vec();
        cmd.extend(dispatch::cache_flags(
            (self.env)("HOME").as_deref(),
            self.tree,
            false,
        ));
        cmd
    }

    // One turn of session `id`: its reply in form, or none where it ended or fell silent without one.
    fn turn(
        &self,
        s: &Start<'_>,
        id: &str,
        new: bool,
        prompt: &str,
    ) -> Result<Option<String>, String> {
        let mark = marker(self.feature);
        let cmd = self.command(s.agent, id, new);
        let sent = dispatch::start_fed(
            self.common,
            self.tree,
            &format!("{mark}-{}", s.name),
            &cmd,
            (prompt, &Chosen::inherit()),
        )?;
        let alive = || {
            lives(
                Path::new("/proc"),
                u64::from(sent.pid),
                &format!("{mark}-{}", s.name),
            )
        };
        let reply = self.dir.join(format!("{}.md", s.name));
        let last = self.dir.join(format!("{id}.last"));
        let prior = last.exists().then_some(&*last);
        let began = std::time::SystemTime::now();
        let end = |after: Duration| {
            let since = std::time::Instant::now();
            while alive() && since.elapsed() < after {
                std::thread::sleep(STEP.min(after));
            }
            if alive() {
                send(Target::Group(sent.pid), SIGTERM);
            }
        };
        loop {
            // asked before the transcript is read, so that a reply written as the process ended is still seen
            let living = alive();
            let at = session_transcript(id, &self.projects()).unwrap_or_default();
            let (_, code) = await_new_reply(&at, &reply, s.form, prior, Duration::ZERO, STEP)?;
            if code == 0 {
                end(self.grace);
                let kept =
                    std::fs::copy(&reply, &last).and_then(|_| std::fs::read_to_string(&reply));
                return kept
                    .map(Some)
                    .map_err(|e| format!("{}: {e}", last.display()));
            }
            let moved = std::fs::metadata(&at)
                .and_then(|m| m.modified())
                .map_or(began, |t| t.max(began));
            if !living || moved.elapsed().unwrap_or_default() >= self.silent {
                end(Duration::ZERO);
                return Ok(None);
            }
            std::thread::sleep(STEP.min(self.silent));
        }
    }

    // What a reviewer said, logged as a check's pass and kept as the guard's last verdict (a transcript of two lines).
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.return_logged
    fn reviewed(&self, s: &Start<'_>, id: &str, reply: &str) -> Result<(), String> {
        let kept = self.dir.join("session/subagents");
        let line = |role: &str, text: &str| {
            json!({"message": {"role": role, "content": [{"type": "text", "text": text}]}})
                .to_string()
        };
        let two = format!("{}\n{}\n", line("user", s.prompt), line("assistant", reply));
        std::fs::create_dir_all(&kept)
            .and_then(|()| std::fs::write(kept.join(format!("agent-{id}.jsonl")), two))
            .map_err(|e| format!("{}: {e}", kept.display()))?;
        let at = session_transcript(id, &self.projects()).unwrap_or_default();
        let returned = json!({"agent_type": s.agent, "agent_id": id, "agent_transcript_path": at});
        let now = karo_os::iso::parse(&karo_gate_core::record::repo::utc_now()).unwrap_or(0.0);
        passes::log_pass(self.common, "returned", &returned, now);
        Ok(())
    }
}

impl Hands for Real<'_> {
    fn agent(&self, s: Start<'_>) -> Result<Said, String> {
        let id = s.resume.map_or_else(uuid4, str::to_owned);
        let mut said = self.turn(&s, &id, s.resume.is_none(), s.prompt)?;
        if said.is_none() && session_transcript(&id, &self.projects()).is_some() {
            said = self.turn(&s, &id, false, NUDGE)?;
        }
        let text =
            said.ok_or_else(|| format!("{} gave no reply in form (session {id})", s.agent))?;
        if s.agent.starts_with(REVIEWER) {
            self.reviewed(&s, &id, &text)?;
        }
        Ok(Said { id, text })
    }

    // PROCESS: LATER_ROUND_READS_DIFF.later_round_rewritten
    // PROCESS: LATER_ROUND_READS_DIFF.routed_to_verify
    fn routed(&self, prompt: &str) -> Result<(String, String), String> {
        let tool = json!({"subagent_type": REVIEWER, "prompt": prompt});
        // no session id: the guard then reads the tree of `cwd`, and not the coordinator's
        let call = json!({"hook_event_name": "PreToolUse", "tool_name": "Agent", "tool_input": tool, "cwd": self.tree, "transcript_path": self.dir.join("session.jsonl")});
        let at = karo_os::kept_build::script(self.tree, "scripts/hooks/karo-guard.sh");
        let mut guard = karo_os::tool::command(&at.to_string_lossy());
        karo_os::kept_build::serve(&mut guard, self.tree);
        let args = ["--only", "review-round-hooks", "PreToolUse"];
        let said = ask_command(guard, self.tree, &args, &call.to_string())
            .map_err(|e| format!("{}: {e}", at.display()))?;
        if !said.ok() {
            return Err(said.err.trim_end().to_owned());
        }
        let answer: Value = serde_json::from_str(&said.out).unwrap_or(Value::Null);
        let updated = &answer["hookSpecificOutput"]["updatedInput"];
        let now = if updated.is_object() {
            updated
        } else {
            &call["tool_input"]
        };
        Ok((
            super::text(now, "subagent_type"),
            super::text(now, "prompt"),
        ))
    }

    fn make(&self, args: &[&str]) -> (i32, String) {
        let said = asked(self.tree, "make", &[&["-s"], args].concat(), "");
        (said.code, said.out + &said.err)
    }

    fn git(&self, args: &[&str]) -> (i32, String) {
        let said = asked(self.tree, "git", args, "");
        (said.code, said.out)
    }
}

// The cycle of the ask that stands for `feature` under `common`, whole: its tree made, or the one a stopped cycle left taken up, the loop
// run, and the tree dropped where all of it is filed. Its line is printed, for the runner to say.
#[must_use]
pub fn cli(common: &Path, env: &(dyn Fn(&str) -> Option<String> + Sync), feature: &str) -> Reply {
    let said = |line: String, code| Reply {
        stdout: format!("{line}\n"),
        stderr: String::new(),
        code,
    };
    let stopped = |why: String| {
        said(
            format!("{}{feature}: STOPPED at round 0 - {why}", super::LINE),
            1,
        )
    };
    let laid = ask::all(common)
        .into_iter()
        .find(|v| super::text(v, "feature") == feature);
    let Some(ask) = laid.map(|v| ask::of(&v)) else {
        return stopped("no ask of this feature stands (make spec-cycle)".to_owned());
    };
    let home = karo_text::layout::Layout::from_common(common).coordinator();
    let named = format!("FOR={}", marker(feature));
    let tree = home.with_file_name(format!(
        "{}{}",
        karo_text::names::PAPERWORK_PREFIX,
        marker(feature)
    ));
    if !tree.is_dir() {
        let made = asked(&home, "make", &["-s", "paperwork-tree", &named], "");
        if !tree.is_dir() {
            return stopped(format!("no tree: {}", clause(&(made.out + &made.err))));
        }
    }
    let opening = format!("{feature}-");
    let spec = karo_gate_core::spec_dir::all(&tree)
        .into_iter()
        .find(|d| karo_gate_core::spec_dir::name(d).starts_with(&opening));
    let Some(dir) = spec.as_deref().and_then(|d| d.strip_prefix(&tree).ok()) else {
        return stopped(format!(
            "no feature directory of {feature} in {}",
            tree.display()
        ));
    };
    let Some(program) = dispatch::program(env, crate::gate::exe().is_none()) else {
        return stopped("no program to start an agent with".to_owned());
    };
    let stamp = karo_gate_core::record::repo::utc_now().replace(':', "");
    let hands = Real {
        common,
        env,
        tree: &tree,
        feature,
        dir: ask::home(common).join(format!("{feature}-{stamp}")),
        program,
        silent: SILENT,
        grace: GRACE,
    };
    let _ = std::fs::create_dir_all(&hands.dir);
    let (line, done) = run(
        &hands,
        &ask,
        &tree.to_string_lossy(),
        &dir.to_string_lossy(),
    );
    if done {
        // work it still holds keeps it, and the next cycle of the feature takes it up
        let _ = asked(&home, "make", &["-s", "paperwork-tree-drop", &named], "");
    }
    said(line, i32::from(!done))
}
