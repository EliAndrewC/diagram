// An actor's segments: its lines in time order cut into its turns, its runs and its waits, each keyed to the task it is booked
// to. The rules are in `book.rs`'s opening comment.

use std::collections::HashSet;

use super::super::super::events::{is, or_s, t_of, Event, Raised, IDLE_CAP_S};
use super::{fallback, gm_own, is_wait, key_of, program, tool_cat, Cand, Ix, Seg, What, STOPPED};

impl Ix<'_> {
    // The prefix of the categories of an actor's turns: a headless run-list builder's are a builder's, though it is a session
    // of its own.
    fn prefix(&self, who: &str, builder: bool) -> &'static str {
        if builder || self.headless.contains_key(who) {
            "builders"
        } else {
            "main session"
        }
    }

    pub(super) fn segments(
        &self,
        who: &str,
        lines: &[&Event],
        builder: bool,
    ) -> Result<Vec<Seg>, Raised> {
        let posted: HashSet<String> = lines
            .iter()
            .filter(|e| is(e, "ev", "PostToolUse") || is(e, "ev", "PostToolUseFailure"))
            .map(|e| or_s(e, "id"))
            .collect();
        let prefix = self.prefix(who, builder);
        let mut open: Vec<&Event> = Vec::new();
        let mut out = Vec::new();
        let mut between: Option<&Event> = None;
        for (i, a) in lines.iter().enumerate() {
            let ev = or_s(a, "ev");
            match ev.as_str() {
                "PreToolUse" if posted.contains(&or_s(a, "id")) => open.push(a),
                "PostToolUse" | "PostToolUseFailure" => {
                    open.retain(|o| or_s(o, "id") != or_s(a, "id"));
                }
                "Stop" if !builder => between = Some(a),
                "UserPromptSubmit" => between = None,
                _ => {}
            }
            let Some(b) = lines.get(i + 1) else { break };
            let (x, y) = (t_of(a)?, t_of(b)?);
            if y <= x {
                continue;
            }
            let key = self.tiered(key_of(a), x, fallback(a));
            let what = if let Some(stop) = between {
                self.after_stop(who, stop, b, y - x)
            } else if ev == "SubagentStop" || is(b, "ev", "SubagentStart") {
                // from a builder's stop to its next line (its resumption's start, or its next call where no log read holds that
                // start), and from its last line to a start whose stop no log read holds, the builder is stopped. Read as a
                // turn, the gap would be booked to the tool of its next call; it is a wait on its own work in flight, else on
                // being resumed.
                What::Wait(
                    self.owned.get(who).cloned().unwrap_or_default(),
                    STOPPED.to_owned(),
                )
            } else if let Some(o) = open.last() {
                let tool = or_s(o, "tool");
                match self.run_of.get(or_s(o, "id").as_str()) {
                    Some(&r) if tool == "Bash" && is_wait(&self.run_cats[r].0) => What::Wait(
                        self.owned.get(who).cloned().unwrap_or_default(),
                        program::WAIT.to_owned(),
                    ),
                    Some(&r) if tool == "Bash" => What::Run(r),
                    _ => What::Own(tool_cat(prefix, &tool)),
                }
            } else if y - x > IDLE_CAP_S {
                What::Own("idle (over an hour)".to_owned())
            } else {
                let tool = if is(b, "ev", "PreToolUse") {
                    or_s(b, "tool")
                } else {
                    String::new()
                };
                // where background work of a builder's own ended inside its turn, the turn up to that end is a wait on that
                // work
                let held: Vec<Cand> = if builder {
                    self.owned
                        .get(who)
                        .into_iter()
                        .flatten()
                        .copied()
                        .filter(|c| {
                            let (s0, s1) = self.span(*c);
                            s0 <= x && x < s1 && s1 <= y
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let w_end = held.iter().map(|c| self.span(*c).1).fold(x, f64::max);
                if w_end > x {
                    out.push(Seg {
                        t0: x,
                        t1: w_end,
                        key: key.clone(),
                        who: who.to_owned(),
                        what: What::Wait(
                            held,
                            "builders: waiting on its background work".to_owned(),
                        ),
                    });
                }
                if y > w_end {
                    out.push(Seg {
                        t0: w_end,
                        t1: y,
                        key,
                        who: who.to_owned(),
                        what: What::Own(tool_cat(prefix, &tool)),
                    });
                }
                continue;
            };
            out.push(Seg {
                t0: x,
                t1: y,
                key: gm_own(key, &what),
                who: who.to_owned(),
                what,
            });
        }
        Ok(out)
    }
}
