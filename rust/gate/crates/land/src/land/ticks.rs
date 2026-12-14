//! THE TICKS AND THE PUSH (405 T51, D24; split from `land.rs` at the 1,000-line bar by 461 T101, which made the ticks each feature's
//! own): every group's tasks ticked, each group's ticks committed, and the one `scripts/sync-with-main.sh done` that carries the work
//! and the ticks - or every tick put back.

use std::fmt::Write as _;

use super::{groups, head, landing, name_of, rel_of, Group, Land, MERGED};

impl Land {
    /// ONE PUSH, THE TICKS IN IT (405 T51, D24): T13's landing pushed its work, then its ticks - two runs of every push check. In a
    /// landing of several features (461 T101) every group's tasks are ticked, then each group's ticks committed, one commit a
    /// feature in the subject a landing's commit has always had, and the one push carries them all; a tick refused, or a commit that
    /// fails, puts every group's ticks back - the commits already made by a revert each, never rewritten.
    pub(super) fn tick_and_push(&self, groups: &[Group], note: &str) -> Result<i32, String> {
        // a task let through on the lane batch's snapshot's box alone has none here to tick (477 T187, `snapshot_box`), its tick its
        // promotion's onto develop (477 T198) and owed to the session where that refused
        let groups = &self.on_tree(groups)[..];
        // A LANE BATCH TICKS NOTHING (477 T198; the GM 2026-12-08, specs/477-lane-builder-followups/request.md: "we do indeed tick off tasks as they reach develop, rather than
        // when they reach main"): its boxes ticked as the correctness tier moved `develop` over them (the lane's
        // `snapshot/promoted.rs`), and the batch carries those ticks; a box still open here is one that tick refused, owed to the
        // session by its own line. A landing by hand ticks as before.
        // PROCESS: TASK_TICK_BRANCH
        let untick = self.lane_untick(groups);
        let groups = untick.as_deref().unwrap_or(groups);
        let (named, plain) = (groups::named(groups), groups::plain(groups));
        // A WRITER THAT ARRIVED DURING THE GATE (451 T242): met here, before anything is ticked - the push would refuse its dirty
        // clone, and a tick's put-back would take its edits of the feature's files with the tick's
        let writer = self.writer_refusal(&plain)?;
        if !writer.is_empty() {
            self.warn(&format!(
                "land: refused before the ticks - nothing ticked, nothing pushed: {writer}"
            ));
            return Ok(2);
        }
        let how = if named.len() > 1 {
            format!("landed in batch {}", named.join("+"))
        } else {
            "landed".to_owned()
        };
        // the tasks the landing ticks: `--landing` is honored for these alone - AND THE FEATURE BEING LANDED, named to the push: its
        // gated merge read `.specify/feature.json`, which `make claim` points at a feature filed mid-task - 443 T12's landing ran its
        // whole gate, then refused as 445's (2026-10-28). Of several features the push names the primary group ([`groups`])
        let primary = &groups[self.primary.get()];
        self.export("L7R_LAND_TICKS", &primary.tasks.join(" "));
        self.export("SPECIFY_FEATURE", &name_of(&primary.d));
        // ...AND THE RULING THAT THEY LAND BESIDE ANOTHER STARTED TASK (451 T101): the push and the CI merge ask the mark's hold again,
        // of every feature the delta carries, so each group's ruling is told (461 T101)
        self.export_ready(groups, self.primary.get())?;
        // THE FIX THAT LANDS WITH ITS TASK (451 T182): a round-arbiter tooling fix left pending on one of these tasks (`make
        // arbiter-fix-done ... LANDING=`) gets its done row now, so the tick commit carries it and fix and tick reach main in one push;
        // before the ticks, because the closing check at a feature's last tick reads the open fixes too
        let now = l7r_gate_core::record::repo::utc_now();
        // - every group told every group's tasks (468 T167): a fix pending on one group's task for another's ruling is settled into
        // its home's log once, by whichever group comes first
        let batch = groups::ticked(groups);
        let mut settled = Vec::new();
        for g in groups {
            // ...where this landing carries the work the entry was written for (461 T151: a hand-in's entry names its commit)
            let held = &l7r_gate_task::builder_done::holds_at;
            settled.push(landing::settle_landing(
                &self.root, &g.d, &batch, &now, held,
            )?);
        }
        let mut failed = Vec::new();
        for g in groups {
            for task in &g.tasks {
                let own = note_for(note, &name_of(&g.d));
                let rc = self.tick((g, &batch), task, &format!("{how}: {own}"))?;
                if rc != 0 {
                    failed.push(g.token(task));
                }
            }
        }
        if !failed.is_empty() {
            // the ticks already written put back: a landing that does not push ticks nothing - and an archive a tick created, which a
            // checkout leaves: an earlier task of the batch archived in a new tasks-done.md (or plan-done.md) would read ticked beside
            // its box put back open (feature 449 T142)
            for g in groups {
                self.put_back(&g.d, &[])?;
            }
            // ...and the fixes' rows, a log in another feature's directory among them: still pending, for the landing that pushes
            for s in &settled {
                s.undo()?;
            }
            self.warn(&format!(
                "land: {} refused its tick (above) - nothing landed, nothing ticked",
                failed.join(", ")
            ));
            return Ok(2);
        }
        let Some(shas) = self.commit_ticks(groups, &settled)? else {
            return Ok(2);
        };
        let rc = self.loud(
            &[&self.script("sync-with-main.sh"), "done"],
            &[("L7R_LAND_TICKS", &primary.tasks.join(" "))],
        )?;
        self.pushed.set(rc == 0 || rc == MERGED);
        if rc == 0 || rc == MERGED {
            for s in &settled {
                landing::forget(&self.root, &s.triggers)?;
                let said = s.said();
                if !said.is_empty() {
                    self.say(said.trim_end());
                }
            }
        }
        if rc == MERGED {
            // PUSHED, WITH OTHER SESSIONS' EDITS MERGED INTO FILES IT TOUCHED (405 T107: T107's landing pushed its tick, then reverted it
            // in the clone as if nothing had landed, so the clone's next push would have unticked main): the ticks stand
            self.warn(&format!("land: {} landed and ticked - but the pull merged other sessions' edits into files it touched: rerun the gate now (MEASURE_OK names it), then scripts/sync-with-main.sh render-sync", named.join(" ")));
            return Ok(rc);
        }
        if rc != 0 {
            let mut back: Vec<String> = Vec::new();
            for sha in shas.iter().rev() {
                let said = self.revert_ticks(sha)?;
                if !back.contains(&said) {
                    back.push(said);
                }
            }
            self.warn(&format!(
                "land: the push failed (exit {rc}) - {}",
                back.join("; ")
            ));
            return Ok(rc);
        }
        if named.is_empty() {
            self.say("land: the work landed - no task ticked");
        } else {
            self.say(&format!("land: {} landed and ticked", named.join(" ")));
        }
        Ok(0)
    }

    /// Each group's ticks committed, one commit a feature; the commits, or `None` where one failed - said, every tick put back, the
    /// commits already made reverted.
    fn commit_ticks(
        &self,
        groups: &[Group],
        settled: &[landing::Settled],
    ) -> Result<Option<Vec<String>>, String> {
        let mut shas: Vec<String> = Vec::new();
        for (i, (g, s)) in groups.iter().zip(settled).enumerate() {
            // A GROUP OF NO TASK COMMITS NOTHING (461 T262): a lane batch's tickless landing has nothing to tick, and its empty commit
            // failed the landing after a green gate
            if g.tasks.is_empty() && s.homes.is_empty() {
                continue;
            }
            let rel = rel_of(&self.root, &g.d);
            // a fix's row is written to its home's log (451 T182); a tick's honored escape writes its record to the run records'
            // store, outside the tree, so the add names no record (462 T595)
            let homes: Vec<String> = s.homes.iter().map(|(p, _)| rel_of(&self.root, p)).collect();
            let mut add = vec!["git", "add", "--", &rel];
            add.extend(homes.iter().map(String::as_str));
            let message = format!(
                "{}: {} ticked (make land)",
                name_of(&g.d),
                g.tasks.join(" ")
            );
            // THE TICK COMMITTED, OR PUT BACK - NEVER LEFT STAGED (451 T242: T238's tick commit made nothing, unread, and the revert was
            // aimed at the commit before it)
            match self.commit_tick(&add, &message)? {
                Ok(sha) => shas.push(sha),
                Err(why) => {
                    self.put_back(&g.d, &add[3..])?;
                    for later in &groups[i + 1..] {
                        self.put_back(&later.d, &[])?;
                    }
                    let earlier = self.revert_each(&shas)?;
                    for s in settled {
                        s.undo()?;
                    }
                    self.warn(&format!("land: the tick's commit failed ({why}) - its ticks put back, nothing staged, nothing landed{earlier}; land again"));
                    return Ok(None);
                }
            }
        }
        Ok(Some(shas))
    }

    /// The tick commits a later group's failed commit leaves behind, each reverted with a new commit, the last made first; what the
    /// refusal adds - nothing where there was none.
    fn revert_each(&self, shas: &[String]) -> Result<String, String> {
        let mut said = String::new();
        for sha in shas.iter().rev() {
            let back = self.revert_ticks(sha)?;
            let _ = write!(said, "; the tick commit {} before it: {back}", head(sha, 9));
        }
        Ok(said)
    }
}

/// The lane's tail on a batch's note (`lane`'s `runner/run/attempt.rs`, `note_of`): every feature's note keeps it.
const LANE_TAIL: &str = " - landed by the lane, batch ";

/// FEATURE `feature`'s OWN NOTE (468 T198): the lane's note is every change's subject joined by `"; "`, and one note ticked into
/// every feature's tasks-done.md made 470's quote 463 T193's requirement id, which spec-lint refused as undefined in 470's spec
/// (lane-205, pushed twice in vain). A subject opening `<number> T<n>` is that feature's; it runs to the next `"; "` before
/// another such opening, so a subject's own `;` stays inside it. Each feature keeps its own subjects, the text before the first
/// owned one and the lane's tail; a note with no owned subject (a hand landing's) is kept whole.
pub(super) fn note_for(note: &str, feature: &str) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    let (body, tail) = note
        .rfind(LANE_TAIL)
        .map_or((note, ""), |at| note.split_at(at));
    let mut parts: Vec<(Option<&str>, &str)> = Vec::new();
    let mut start = 0;
    for (at, _) in body.match_indices("; ") {
        if owner(&body[at + 2..]).is_some() {
            parts.push((owner(&body[start..]), &body[start..at]));
            start = at + 2;
        }
    }
    parts.push((owner(&body[start..]), &body[start..]));
    if parts.iter().all(|(o, _)| o.is_none()) {
        return note.to_owned();
    }
    let kept: Vec<&str> = parts
        .into_iter()
        .filter(|(o, _)| o.is_none_or(|o| o == number))
        .map(|(_, text)| text)
        .collect();
    format!("{}{tail}", kept.join("; "))
}

/// The feature number a subject opens with (`470 T128: ...`, `463 T035, T190: ...`), or `None`.
fn owner(subject: &str) -> Option<&str> {
    let digits = subject.find(|c: char| !c.is_ascii_digit())?;
    let rest = subject[digits..].strip_prefix(" T")?;
    (digits > 0 && rest.starts_with(|c: char| c.is_ascii_digit())).then(|| &subject[..digits])
}

impl Land {
    /// Under `L7R_LANE_BATCH`, `groups` with no task left to tick, each task left said once (477 T198); `None` for a hand landing.
    fn lane_untick(&self, groups: &[Group]) -> Option<Vec<Group>> {
        let batch = self.root.var("L7R_LANE_BATCH");
        let batch = l7r_shared::py_text::strip(&batch);
        if batch.is_empty() {
            return None;
        }
        let open: Vec<String> = groups
            .iter()
            .flat_map(|g| g.tasks.iter().map(|t| g.token(t)))
            .collect();
        if !open.is_empty() {
            self.say(&format!(
                "land: lane batch {batch} ticks nothing - a box ticks when it reaches develop (477 T198); {} still open there, its promotion's tick owed to the session (make tick F= T= NOTE=)",
                open.join(", ")
            ));
        }
        Some(
            groups
                .iter()
                .map(|g| Group {
                    tasks: Vec::new(),
                    ..g.clone()
                })
                .collect(),
        )
    }
}
