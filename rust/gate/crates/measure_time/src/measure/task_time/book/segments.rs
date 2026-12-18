// An actor's SEGMENTS (the booking's doc, `book.rs`): its lines in time order cut into its turns, its runs and its waits, each
// keyed to the task it is booked to. Moved out of `book.rs` whole when 472 T29 took that file past the 1,000-line bar.

use std::collections::HashSet;

use super::super::super::events::{is, or_s, t_of, Event, Raised, IDLE_CAP_S};
use super::{fallback, gm_own, is_wait, key_of, program, tool_cat, Cand, Ix, Seg, What, STOPPED};

impl Ix<'_> {
    // An actor's turns' prefix: a builder's, a headless run-list builder's too (477 T746), else the main session's.
    fn prefix(&self, who: &str, builder: bool) -> &'static str {
        if builder || self.headless.contains_key(who) {
            "builders"
        } else {
            "main session"
        }
    }

    // An actor's segments from its lines in time order (the module's doc).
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
                // a builder's stop to its next line - its resumption's start, or its next call where no log read holds that start -
                // and its last line before a start, where none holds the stop, is the builder STOPPED, never its model's turn (451 T345: booked by the tool its next call was, 21 resumed
                // builders' gaps summed to 67.7 min of turns on 2026-11-26): a wait on its own work in flight, else on being resumed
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
                // a builder's turn that ends after its own background work did is a wait on it up to that end (the module's doc)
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
