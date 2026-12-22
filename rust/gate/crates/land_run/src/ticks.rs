// THE PUSH (405 T51, D24; split from `land.rs` at the 1,000-line bar by 461 T101): the one `scripts/sync-with-main.sh done` that
// carries the landing's work, writing nothing of its own. The file keeps its name, which `docs/process/TASK_TICK_BRANCH` cites
// (486 T14 rewrites that decision).
//
// A LANDING TICKS NOTHING (486 T07, plan D3; spec FR-003): a box ticks inside the hand-in that carries its work (486 T05, plan D2),
// so it reaches `main` wherever its work does, and a landing that wrote a tick of its own on `main` was a second writer of the same
// record (2026-12-13: lane-448's tick of 477 T472 on main, merged back beside its open line, check-2565 refused). Where it was:
// 405 T51's tick commit a feature, put back where a tick refused or its commit failed and reverted where the push failed, and 477
// T198's lane batch that ticked nothing beside it. A box still open here - a hand-in made before 486 T05 - is said once, its tick
// owed to `make tick` (486 T13 ticks those).
//
// NOR DOES IT SETTLE A ROUND-ARBITER FIX (486 T16, plan D8; spec FR-011): a fix's state is its tracked row, written by the commit
// that carries or pends it, so its done-ness reaches main with that commit. Where it was: 451 T182's commit of the fixes' rows
// before the push (`reviews`' `settle_landing`), reverted where the push failed.

use super::{groups, name_of, Group, Land, MERGED};

impl Land {
    // The push, after the writer's check: its exit code. A writer that arrived during the gate refuses it before anything is pushed
    // (451 T242).
    pub fn push(&self, groups: &[Group]) -> Result<i32, String> {
        let (named, plain) = (groups::named(groups), groups::plain(groups));
        // A WRITER THAT ARRIVED DURING THE GATE (451 T242): met here, before anything is pushed - the push would refuse its
        // dirty clone. The words are the lane's to read (`lane_batch/src/run.rs`'s `BEFORE_PUSH`)
        let writer = self.writer_refusal(&plain)?;
        if !writer.is_empty() {
            self.warn(&format!(
                "land: refused before the push - nothing pushed: {writer}"
            ));
            return Ok(2);
        }
        // PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing
        if !named.is_empty() {
            self.say(&format!("land: {} not ticked - a landing ticks nothing (486 T07, plan D3): a box ticks inside the hand-in that carries its work, so one handed in before that is owed its tick (make tick F= T= NOTE=)", named.join(", ")));
        }
        // the landed tasks, which the push still reads as `L7R_LAND_TICKS` (its hold and its gated merge) - AND THE FEATURE BEING
        // LANDED, named to the push: its gated merge read `.tooling/feature.json`, which `make claim` points at a feature filed
        // mid-task - 443 T12's landing ran its whole gate, then refused as 445's (2026-10-28). Of several features the push names the
        // primary group ([`groups`])
        let primary = &groups[self.primary.get()];
        // PROCESS: LANDING_TAKES_FINISHED_WORK.landing_own_tasks
        self.export("L7R_LAND_TICKS", &primary.tasks.join(" "));
        self.export("SPECIFY_FEATURE", &name_of(&primary.d));
        // ...AND THE RULING THAT THEY LAND BESIDE ANOTHER STARTED TASK (451 T101): the push and the CI merge ask the mark's hold again,
        // of every feature the delta carries, so each group's ruling is told (461 T101)
        self.export_ready(groups, self.primary.get())?;
        let rc = self.loud(
            &[&self.script("sync-with-main.sh"), "done"],
            &[("L7R_LAND_TICKS", &primary.tasks.join(" "))],
        )?;
        self.pushed.set(rc == 0 || rc == MERGED);
        let landed = if named.is_empty() {
            "the work".to_owned()
        } else {
            named.join(" ")
        };
        if rc == MERGED {
            // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.reasoned_escape
            // PUSHED, WITH OTHER SESSIONS' EDITS MERGED INTO FILES IT TOUCHED (405 T107): what it pushed stands
            self.warn(&format!("land: {landed} landed - but the pull merged other sessions' edits into files it touched: rerun the gate now (MEASURE_OK names it), then scripts/sync-with-main.sh render-sync"));
            return Ok(rc);
        }
        if rc != 0 {
            self.warn(&format!(
                "land: the push failed (exit {rc}) - nothing landed; fix it and run make land again"
            ));
            return Ok(rc);
        }
        if named.is_empty() {
            self.say("land: the work landed - no task ticked");
        } else {
            self.say(&format!("land: {landed} landed, nothing ticked"));
        }
        Ok(0)
    }
}
