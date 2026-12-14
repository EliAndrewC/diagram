//! THE PUSH (405 T51, D24; split from `land.rs` at the 1,000-line bar by 461 T101): the one `scripts/sync-with-main.sh done` that
//! carries the landing's work, with the round arbiter's fixes it settles in one commit of their own. The file keeps its name, which
//! `docs/process/TASK_TICK_BRANCH` cites (486 T14 rewrites that decision).
//!
//! A LANDING TICKS NOTHING (486 T07, plan D3; spec FR-003): a box ticks inside the hand-in that carries its work (486 T05, plan D2),
//! so it reaches `main` wherever its work does, and a landing that wrote a tick of its own on `main` was a second writer of the same
//! record (2026-12-13: lane-448's tick of 477 T472 on main, merged back beside its open line, check-2565 refused). Where it was:
//! 405 T51's tick commit a feature, put back where a tick refused or its commit failed and reverted where the push failed, and 477
//! T198's lane batch that ticked nothing beside it. A box still open here - a hand-in made before 486 T05 - is said once, its tick
//! owed to `make tick` (486 T13 ticks those).

use super::{groups, landing, name_of, rel_of, reverted, Group, Land, MERGED};

impl Land {
    /// The push, after the writer's check and the fixes' rows: its exit code. A writer that arrived during the gate refuses it before
    /// anything is written (451 T242); a commit of the rows that fails, or a push that fails, puts them back.
    pub(super) fn push(&self, groups: &[Group]) -> Result<i32, String> {
        let (named, plain) = (groups::named(groups), groups::plain(groups));
        // A WRITER THAT ARRIVED DURING THE GATE (451 T242): met here, before the fixes' rows are written - the push would refuse its
        // dirty clone, and a put-back would take its edits with the rows. The words are the lane's to read (`runner/run.rs`'s `TICKS`)
        let writer = self.writer_refusal(&plain)?;
        if !writer.is_empty() {
            self.warn(&format!(
                "land: refused before the ticks - nothing ticked, nothing pushed: {writer}"
            ));
            return Ok(2);
        }
        // PROCESS: TASK_TICK_BRANCH
        if !named.is_empty() {
            self.say(&format!("land: {} not ticked - a landing ticks nothing (486 T07, plan D3): a box ticks inside the hand-in that carries its work, so one handed in before that is owed its tick (make tick F= T= NOTE=)", named.join(", ")));
        }
        // the landed tasks, which the push still reads as `L7R_LAND_TICKS` (its hold and its gated merge) - AND THE FEATURE BEING
        // LANDED, named to the push: its gated merge read `.specify/feature.json`, which `make claim` points at a feature filed
        // mid-task - 443 T12's landing ran its whole gate, then refused as 445's (2026-10-28). Of several features the push names the
        // primary group ([`groups`])
        let primary = &groups[self.primary.get()];
        self.export("L7R_LAND_TICKS", &primary.tasks.join(" "));
        self.export("SPECIFY_FEATURE", &name_of(&primary.d));
        // ...AND THE RULING THAT THEY LAND BESIDE ANOTHER STARTED TASK (451 T101): the push and the CI merge ask the mark's hold again,
        // of every feature the delta carries, so each group's ruling is told (461 T101)
        self.export_ready(groups, self.primary.get())?;
        // THE FIX THAT LANDS WITH ITS TASK (451 T182): a round-arbiter tooling fix left pending on one of these tasks (`make
        // arbiter-fix-done ... LANDING=`) gets its done row now, in a commit of its own, so fix and work reach main in one push - every
        // group told every group's tasks (468 T167): a fix pending on one group's task for another's ruling is settled into its home's
        // log once, by whichever group comes first
        let now = l7r_gate_core::record::repo::utc_now();
        let batch = groups::ticked(groups);
        let mut settled = Vec::new();
        for g in groups {
            // ...where this landing carries the work the entry was written for (461 T151: a hand-in's entry names its commit)
            let held = &l7r_gate_task::builder_done::holds_at;
            settled.push(landing::settle_landing(
                &self.root, &g.d, &batch, &now, held,
            )?);
        }
        let Some(rows) = self.commit_rows(groups, &settled)? else {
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
        let landed = if named.is_empty() {
            "the work".to_owned()
        } else {
            named.join(" ")
        };
        if rc == MERGED {
            // PUSHED, WITH OTHER SESSIONS' EDITS MERGED INTO FILES IT TOUCHED (405 T107): what it pushed stands
            self.warn(&format!("land: {landed} landed - but the pull merged other sessions' edits into files it touched: rerun the gate now (MEASURE_OK names it), then scripts/sync-with-main.sh render-sync"));
            return Ok(rc);
        }
        if rc != 0 {
            let back = match rows {
                Some(sha) => self.revert_rows(&sha)?,
                None => "nothing landed; fix it and run make land again".to_owned(),
            };
            self.warn(&format!("land: the push failed (exit {rc}) - {back}"));
            return Ok(rc);
        }
        if named.is_empty() {
            self.say("land: the work landed - no task ticked");
        } else {
            self.say(&format!("land: {landed} landed, nothing ticked"));
        }
        Ok(0)
    }

    /// The fixes' rows of every group committed, in one commit (none where no fix settled): `Some` of its id, or `None` where it failed
    /// - said, the rows put back, nothing staged.
    fn commit_rows(
        &self,
        groups: &[Group],
        settled: &[landing::Settled],
    ) -> Result<Option<Option<String>>, String> {
        // a fix's row is written to its home's log (451 T182); a tick's honored escape writes its record to the run records' store,
        // outside the tree, so the add names no record (462 T595)
        let homes: Vec<String> = settled
            .iter()
            .flat_map(|s| s.homes.iter().map(|(p, _)| rel_of(&self.root, p)))
            .collect();
        if homes.is_empty() {
            return Ok(Some(None));
        }
        let mut add = vec!["git", "add", "--"];
        add.extend(homes.iter().map(String::as_str));
        let message = format!(
            "{}: the round arbiter's fixes settled (make land)",
            name_of(&groups[0].d)
        );
        // THE ROWS COMMITTED, OR PUT BACK - NEVER LEFT STAGED (451 T242: T238's tick commit made nothing, unread, and the revert was
        // aimed at the commit before it)
        match self.commit_tried(&add, &message)? {
            Ok(sha) => Ok(Some(Some(sha))),
            Err(why) => {
                let mut reset = vec!["git", "reset", "-q", "--"];
                reset.extend(&add[3..]);
                self.run(&reset, &[])?;
                for s in settled {
                    s.undo()?;
                }
                self.warn(&format!("land: the fix rows' commit failed ({why}) - the rows put back, nothing staged, nothing landed; land again"));
                Ok(None)
            }
        }
    }

    /// Put a failed push's rows back with a new commit (nothing rewritten), and say what happened. A push whose pull stopped on a merge
    /// conflict leaves the merge in progress, and git refuses the revert then (2026-10-25, 422 T02: the message said "its ticks reverted"
    /// while the tick commit stood) - so the revert's own exit code decides the message.
    fn revert_rows(&self, sha: &str) -> Result<String, String> {
        let (rc, out) = self.run(&["git", "revert", "--no-edit", sha], &[])?;
        Ok(reverted(rc, &out, sha))
    }
}
