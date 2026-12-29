// THE SPEC CYCLE AS A PROGRAM: one spec or plan amendment taken from its draft to FAITHFUL (`make spec-cycle`). It judges nothing: the
// drafter `spec-amend` and the reviewer `spec-fidelity` are agents, each started headless, and what stood between them was a loop that an
// agent of its own ran, re-reading its whole context at every wait.
//
// - `make spec-cycle F= WHAT= HEADING=` lays an ask down ([`ask`]), one a feature; the runner starts it and says its end ([`sweep`]).
// - The loop is [`run`], over [`Hands`]: the agents, the round guard, `make` and git ([`hands`] holds the real ones).
// - A first plan asked with a first spec is drafted while round 1 judges the spec.
// - The two judgments the loop's agent had are the drafter's, who wrote the amendment: whether it changed what its task's title says, and
//   whether a line that the search for old values names is stale.
//
// PROCESS: SPEC_AMENDMENT_ONE_CYCLE

use serde_json::Value;

use karo_check_rounds::checks::rounds::STALE;
use karo_gate_plan::plan::LINT_REFUSED;
use karo_gate_wait_reply::wait_reply::Form;

pub mod ask;
pub mod hands;
pub mod sweep;

// The drafter and the reviewer.
pub const DRAFTER: &str = "spec-amend";
pub const REVIEWER: &str = crate::review::AGENT;
// The last round a cycle may take: past it the round arbiter rules, as the guard on a round holds too.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
const ROUNDS: usize = 5;
// What opens the program's one line of report.
pub const LINE: &str = "spec-cycle ";

// What a cycle is asked for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    pub feature: String,
    pub what: String,
    pub heading: String,
    pub task: String,
    // A first spec's `**Approved**:` and `**Affects**:` lines, as the session gives them.
    pub lines: String,
    // A first plan is asked with the first spec.
    pub plan: bool,
}

// An agent's final reply and the id its session is resumed by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub id: String,
    pub text: String,
}

// A start of an agent: its type, its prompt, the session it resumes, the form of its reply and the name that is saved under.
#[derive(Debug, Clone, Copy)]
pub struct Start<'a> {
    pub agent: &'a str,
    pub prompt: &'a str,
    pub resume: Option<&'a str>,
    pub form: Form,
    pub name: &'a str,
}

// What the loop asks of the world.
pub trait Hands: Sync {
    // An agent run to its final reply.
    //
    // # Errors
    //
    // Why there is none.
    fn agent(&self, s: Start<'_>) -> Result<Said, String>;
    // A review's prompt as the guard on a round passes it, with the agent it routes it to; the round is then counted.
    //
    // # Errors
    //
    // The guard's refusal, whole.
    fn routed(&self, prompt: &str) -> Result<(String, String), String>;
    // A `make` in the cycle's tree: its exit and its words.
    fn make(&self, args: &[&str]) -> (i32, String);
    fn git(&self, args: &[&str]) -> (i32, String);
}

// The words after `head` on the first line of `text` that opens with it, emphasis or not.
fn after<'a>(text: &'a str, head: &str) -> Option<&'a str> {
    let plain = |l: &'a str| l.trim_start_matches(['*', '#', '`', '-', '>', ' ']);
    text.lines()
        .find_map(|l| plain(l).strip_prefix(head))
        .map(|w| w.trim_matches(['*', '`', ' ', '"']))
}

// The item a report's line `head` holds, none where it says `nothing`.
fn open_item<'a>(text: &'a str, head: &str) -> Option<&'a str> {
    after(text, head).filter(|w| !w.is_empty() && !w.to_lowercase().starts_with("nothing"))
}

// The last of `words` that opens a line of a verdict, its markup and a `Verdict:` lead aside.
fn verdict<'a>(text: &str, words: &[&'a str]) -> Option<&'a str> {
    text.lines().rev().find_map(|l| {
        let l = l.trim_start_matches(['*', '#', '`', '-', '>', ' ']);
        let l = l
            .strip_prefix("Verdict")
            .or(l.strip_prefix("VERDICT"))
            .unwrap_or(l);
        let l = l.trim_start_matches([':', '*', '`', ' ']);
        words.iter().find(|w| l.starts_with(**w)).copied()
    })
}

// The line of a reply that says the cycle must stop for the session, whole.
fn unrulable(text: &str) -> Option<String> {
    after(text, "NOT RULABLE").map(|w| format!("NOT RULABLE {w}"))
}

// The commit a drafter's report names, or why the cycle stops.
fn commit_of(text: &str) -> Result<String, String> {
    if let Some(open) = open_item(text, "NOT SETTLED:") {
        return Err(format!("NOT SETTLED: {open}"));
    }
    let sha = after(text, "COMMIT:").and_then(|w| w.split_whitespace().next());
    sha.filter(|s| s.len() >= 7 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .ok_or_else(|| "spec-amend's report names no commit".to_owned())
}

// A cycle at work: where it stands and what it has started.
struct Cycle<'a> {
    hands: &'a dyn Hands,
    ask: &'a Ask,
    tree: &'a str,
    // The feature's directory, from the tree's root.
    dir: &'a str,
    // The commit at which the request is read.
    start: String,
    drafter: String,
    commit: String,
    round: usize,
    reviewers: Vec<String>,
    open: Option<String>,
}

impl Cycle<'_> {
    fn frozen(&self) -> String {
        format!(" REQUEST_AT={}.", self.start)
    }

    // The drafter's next step, resumed; a fresh one on `fresh` where the resume gives no reply.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept
    fn amend(&mut self, name: &str, prompt: &str, fresh: &str) -> Result<String, String> {
        let start = |prompt, resume| {
            let form = Form::SpecAmend;
            self.hands.agent(Start {
                agent: DRAFTER,
                prompt,
                resume,
                form,
                name,
            })
        };
        let resumed = (!self.drafter.is_empty()).then(|| start(prompt, Some(&*self.drafter)));
        let said = match resumed {
            Some(Ok(said)) => said,
            _ => start(fresh, None)?,
        };
        self.commit = commit_of(&said.text)?;
        self.open = open_item(&said.text, "FOR REVIEW:").map(str::to_owned);
        self.drafter = said.id;
        Ok(said.text)
    }

    // The review that `prompt` words for a commit, the drafter's open items with it, as the guard on a round lets it go: its agent and prompt.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.open_items_ruled_in_round
    fn cleared(
        &mut self,
        prompt: &dyn Fn(&str) -> String,
        name: &str,
    ) -> Result<(String, String), String> {
        let refused = |why: &str| format!("the guard on a review's round: {}", clause(why));
        match self.hands.routed(&self.worded(prompt)) {
            Err(why) if why.contains(STALE) => {
                let stands = self.stale_answered(&why, name)?;
                self.hands
                    .routed(&(self.worded(prompt) + &stands))
                    .map_err(|e| refused(&e))
            }
            other => other.map_err(|e| refused(&e)),
        }
    }

    fn worded(&self, prompt: &dyn Fn(&str) -> String) -> String {
        let mut prompt = prompt(&self.commit);
        if let Some(open) = &self.open {
            prompt += &format!(" THE DRAFTER'S OPEN ITEMS: rule each before your verdict word, a line RULED <n>: <the ruling, on its ground: the request quoted, the record's page, the figure re-run>, with a CHANGES REQUIRED verdict where the text must change; NOT RULABLE <n>: <why> only where the request, the record and a re-run leave it open (the GM's words silent, a genuine fork), which alone stops the cycle; an item of yours disputed is withdrawn or held, with its ground. The items: {open}");
        }
        prompt
    }

    // The lines that may still hold an old value, judged by the drafter: it mends those that do, and what it says of the rest goes with the
    // review as the guard's escape. Its open items stay open where its report names none.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop
    fn stale_answered(&mut self, refusal: &str, name: &str) -> Result<String, String> {
        let (Ask { feature, .. }, tree, sha, at) =
            (self.ask, self.tree, &self.commit, self.frozen());
        let say = format!("The review of commit {sha} was refused, since lines of the feature may still hold an old value. Read each: mend and commit those that are stale. Where any stands as it is, add to your report one line, STALE_TERMS_OK: <why they stand, in one sentence>. COMMIT: names your new commit, or {sha} where you changed nothing.{at} The refusal, verbatim:\n{refusal}");
        let fresh = format!("Feature {feature} in {tree}: {say}");
        let open = self.open.take();
        let said = self.amend(&format!("{name}-stale"), &say, &fresh)?;
        self.open = self.open.take().or(open);
        // ESCAPE RECORDED ELSEWHERE: STALE_TERMS_OK
        let why = open_item(&said, "STALE_TERMS_OK:");
        Ok(why.map_or_else(String::new, |w| {
            format!(" STALE_TERMS_OK=\"{}\"", w.replace('"', "'"))
        }))
    }

    // A review the guard let go, run to its reply.
    fn judged(
        &self,
        (agent, prompt): &(String, String),
        form: Form,
        name: &str,
    ) -> Result<Said, String> {
        self.hands.agent(Start {
            agent,
            prompt,
            resume: None,
            form,
            name,
        })
    }

    // The first plan drafted to a scratch file while round 1 judges the spec: its path.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.plan_drafted_beside_review
    fn plan_beside(&self) -> Option<String> {
        let at = format!("/tmp/spec-cycle-{}/plan.md", self.ask.feature);
        let prompt = format!(
            "Draft the first plan on the spec at {}, to {at} alone, while the spec is reviewed.{}",
            self.commit,
            self.frozen()
        );
        let said = self.hands.agent(Start {
            agent: DRAFTER,
            prompt: &prompt,
            resume: Some(&self.drafter),
            form: Form::SpecAmend,
            name: "plan-draft",
        });
        said.ok().map(|_| at)
    }

    // The rounds, from the first draft to FAITHFUL and the drafter's record of it.
    fn rounds(&mut self) -> Result<(), String> {
        let Ask {
            feature,
            what,
            heading,
            task,
            lines,
            plan,
        } = self.ask.clone();
        let (tree, dir, at) = (self.tree, self.dir, self.frozen());
        let mut first = format!("Feature {feature} in {tree}: {what}. The GM's words: the request.md section \"{heading}\".");
        if !lines.is_empty() {
            first += &format!(" Its lines, as they stand:\n{lines}\n");
        }
        first += &at;
        self.round = 1;
        self.amend("r1-amend", &first, &first)?;
        let mut drafted = None;
        loop {
            let (n, from) = (self.round, self.start.clone());
            let prompt = |sha: &str| {
                format!("MODE 2: SPECIFICATION REVIEW of feature {dir} in {tree}, at commit {sha} (git -C {tree} show {sha}: the amendment). The GM's request, verbatim: {dir}/request.md, the section \"{heading}\"; read it whole (a split request.md is an index naming the request/ part that holds it). REQUEST_AT={from}: read the request as it stood there (git -C {tree} show {from}:<its path>), never the live file; words the GM added since are the next amendment's, raise no item on them.")
            };
            let name = format!("r{n}-fidelity");
            // before the plan's drafter starts: the guard's refusal may need that same drafter
            let sent = self.cleared(&prompt, &name)?;
            let sha = self.commit.clone();
            let said = if n == 1 && plan {
                let this = &*self;
                let (said, at) = std::thread::scope(|s| {
                    let beside = s.spawn(|| this.plan_beside());
                    (
                        this.judged(&sent, Form::SpecFidelity, &name),
                        beside.join().ok().flatten(),
                    )
                });
                drafted = at;
                said?
            } else {
                self.judged(&sent, Form::SpecFidelity, &name)?
            };
            self.reviewers.push(said.id);
            if let Some(line) = unrulable(&said.text) {
                return Err(line);
            }
            match verdict(
                &said.text,
                &["FAITHFUL", "CHANGES REQUIRED", "NOT-REVIEWABLE"],
            ) {
                Some("FAITHFUL") => {
                    let mut say = format!("spec-fidelity returned FAITHFUL at round {n} on commit {sha}; record it (your Review history line) and commit.{at}");
                    if !task.is_empty() {
                        say += &format!(" Where the title in {dir}/tasks/F{feature}.{task}.md names a requirement, decision, scope or figure the amendment changed, make the title match the spec's words in the same commit, its other fields untouched; else leave it.");
                    }
                    if plan {
                        say += &drafted.map_or_else(
                            || " Then draft the first plan on the spec as passed, commit it as plan.md and report that commit.".to_owned(),
                            |d| format!(" Then align the plan's draft at {d} to the spec as passed, commit it as plan.md and report that commit."),
                        );
                    }
                    let fresh = format!("Feature {feature} in {tree}: {say}");
                    return self.amend("recorded", &say, &fresh).map(drop);
                }
                Some("CHANGES REQUIRED") if n < ROUNDS => {
                    let head =
                        format!("spec-fidelity verdict, round {n}, on commit {sha}, to {what}.");
                    let whole = format!("{at} The verdict, verbatim:\n{}", said.text);
                    let say = format!("Apply this {head}{whole}");
                    let fresh = format!("Feature {feature} in {tree}: apply this {head} The diff it judged: git -C {tree} show {sha}.{whole}");
                    self.round = n + 1;
                    self.amend(&format!("r{}-amend", n + 1), &say, &fresh)?;
                }
                Some("CHANGES REQUIRED") => {
                    return Err(
                        "CHANGES REQUIRED past the cap: the arbiter's (make arbiter-bundle)"
                            .to_owned(),
                    );
                }
                _ => return Err(format!("NOT-REVIEWABLE: {}", clause(&said.text))),
            }
        }
    }

    // The plan lint's refusal, mended by the drafter in its own wording: the review that follows judges the blocks as mended. Its open items
    // stay open where its report names none.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.plan_review_inside
    fn plan_mended(&mut self, refusal: &str) -> Result<(), String> {
        let (Ask { feature, .. }, tree, at) = (self.ask, self.tree, self.frozen());
        let say = format!("make plan-delta F={feature} refused the plan after FAITHFUL. Mend what it names in the plan's wording alone (a figure's label, a deferral's form), changing no decision, requirement or figure; run it again until it refuses nothing, dispatch nothing it prints, commit and report. What cannot be mended so goes in NOT SETTLED.{at} The refusal, verbatim:\n{refusal}");
        let fresh = format!("Feature {feature} in {tree}: {say}");
        let open = self.open.take();
        self.amend("plan-lint", &say, &fresh)
            .map_err(|why| format!("{why}, after FAITHFUL"))?;
        self.open = self.open.take().or(open);
        Ok(())
    }

    // The plan's blocks that the amendment changed, judged by a fresh reviewer: what the report says of them.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.plan_review_inside
    fn plan_reviewed(&mut self) -> Result<&'static str, String> {
        let delta = |of: &Self| {
            of.hands
                .make(&["plan-delta", &format!("F={}", of.ask.feature)])
        };
        let none = "plan is owed a review";
        let (mut code, mut said) = delta(self);
        // once: a refusal that outlives its mending is the session's, as is one that is not the lint's
        if said.contains(LINT_REFUSED) {
            self.plan_mended(&said)?;
            (code, said) = delta(self);
        }
        // a feature whose plan is not written yet has no block to judge
        if said.contains(none) || said.contains("with a plan.md") {
            return Ok("none owed");
        }
        let at = said.find("MODE 4: PLAN REVIEW").filter(|_| code == 0);
        let Some(at) = at else {
            return Err(format!(
                "plan-delta refused: {}, after FAITHFUL",
                clause(&said)
            ));
        };
        let sent = self.cleared(&|_| said[at..].to_owned(), "plan-review")?;
        let reply = self.judged(&sent, Form::PlanReview, "plan-review")?;
        self.reviewers.push(reply.id);
        if let Some(line) = unrulable(&reply.text) {
            return Err(format!("{line}, after FAITHFUL"));
        }
        // the record the reviewer wrote is what the plan gate reads, so it answers and not the reply's words
        let (_, said) = delta(self);
        if said.contains(none) {
            return Ok("CLEAR");
        }
        Err(format!(
            "plan review not CLEAR: {}, after FAITHFUL",
            clause(&reply.text)
        ))
    }

    // The reviewers' rows of the review ledger, committed alone.
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
    fn ledger(&self) -> String {
        if self.reviewers.is_empty() {
            return "none owed".to_owned();
        }
        let Ask {
            feature,
            what,
            task,
            ..
        } = self.ask;
        let write = format!(
            "WRITE=spec-fidelity rounds 1-{} on {feature}'s {what} {task}",
            self.round
        );
        let agent = format!("AGENT={}", self.reviewers.join(" "));
        let commit = format!("COMMIT={feature} {task}: its ledger rows");
        let (code, said) = self
            .hands
            .make(&["ledger-owed", write.trim_end(), &agent, &commit]);
        if code == 0 {
            "written".to_owned()
        } else {
            format!("NOT written: {}", clause(&said))
        }
    }

    // Whether the GM's request moved while the cycle ran.
    // PROCESS: SPEC_AMENDMENT_ONE_CYCLE.request_frozen
    fn later(&self) -> String {
        let (one, parts) = (
            format!("{}/request.md", self.dir),
            format!("{}/request", self.dir),
        );
        let (moved, _) = self
            .hands
            .git(&["diff", "--quiet", &self.start, "--", &one, &parts]);
        if moved == 0 {
            return "none".to_owned();
        }
        format!("request moved since {}, the next amendment's", self.start)
    }
}

// The first line of `said` that says something, cut short.
fn clause(said: &str) -> String {
    let line = said.lines().map(str::trim).find(|l| !l.is_empty());
    line.unwrap_or("it said nothing")
        .chars()
        .take(300)
        .collect()
}

// The cycle `ask` run in `tree`, whose feature stands at `dir`: its one line of report, and whether it came to FAITHFUL with its commits
// filed. A cycle that stops leaves its tree for the next.
// PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop
#[must_use]
pub fn run(hands: &dyn Hands, ask: &Ask, tree: &str, dir: &str) -> (String, bool) {
    let (_, head) = hands.git(&["rev-parse", "HEAD"]);
    let mut c = Cycle {
        hands,
        ask,
        tree,
        dir,
        start: head.trim().to_owned(),
        drafter: String::new(),
        commit: String::new(),
        round: 0,
        reviewers: Vec::new(),
        open: None,
    };
    let ended = c.rounds().and_then(|()| c.plan_reviewed());
    let ledger = c.ledger();
    let filed = ended.and_then(|plan| match hands.make(&["file-staged", "COMMITTED=1"]) {
        (0, _) => Ok(plan),
        (_, said) => Err(format!("file-staged: {}, after FAITHFUL", clause(&said))),
    });
    let (feature, n, sha, later) = (&ask.feature, c.round, &c.commit, c.later());
    match filed {
        Ok(plan) => (format!("{LINE}{feature}: FAITHFUL at round {n}, {sha}, filed; plan review {plan}; ledger {ledger}; later words {later}"), true),
        Err(why) => (format!("{LINE}{feature}: STOPPED at round {n} - {why}; last commit {}; its tree {tree}; ledger {ledger}; later words {later}", if sha.is_empty() { "none" } else { sha }), false),
    }
}

// The field `k` of an ask's file.
fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests;
