// The push: the one `scripts/sync-with-main.sh done` that carries the landing's work, writing nothing of its own.
// `docs/process/TASK_TICK_BRANCH` cites this file by its name.
//
// A landing ticks nothing: a box ticks inside the hand-in that carries its work, so it reaches `main` wherever its work does. A
// tick the landing wrote on `main` would be a second writer of the same record, merged back beside the box's open line. A box still
// open here is said once, its tick owed to `make tick`.
//
// Nor does it settle a round-arbiter fix: a fix's state is its tracked row, written by the commit that carries or pends it, so it
// reaches main with that commit.

use super::{groups, name_of, Group, Land, MERGED};

impl Land {
    // The push, after the writer's check: its exit code. A writer that arrived during the gate refuses it before anything is
    // pushed.
    // PROCESS: LANDING_WRITES_NO_TRACKED_FILE.push_adds_nothing
    pub fn push(&self, groups: &[Group]) -> Result<i32, String> {
        let (named, plain) = (groups::named(groups), groups::plain(groups));
        // A writer that arrived during the gate is met here, before anything is pushed: the push would refuse its dirty clone. The
        // words are the lane's to read (`BEFORE_PUSH` in `rust/gate/crates/lane_batch/src/run.rs`)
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
        // the landed tasks, which the push reads as `KARO_LAND_TICKS` (its hold and its gated merge), and the feature being landed.
        // The push is told the feature because its gated merge would else read `.tooling/feature.json`, which `make claim` points
        // at a feature filed mid-task, and refuse the landing as that one's. Of several features the push names the primary group
        // ([`groups`])
        let primary = &groups[self.primary.get()];
        // PROCESS: LANDING_TAKES_FINISHED_WORK.landing_own_tasks
        self.export("KARO_LAND_TICKS", &primary.tasks.join(" "));
        self.export("SPECIFY_FEATURE", &name_of(&primary.d));
        // ...and the ruling that they land beside another started task: the push and the CI merge ask the hold again, of every
        // feature the delta carries, so each group's ruling is told
        self.export_ready(groups, self.primary.get())?;
        let rc = self.loud(
            &[&self.script("sync-with-main.sh"), "done"],
            &[("KARO_LAND_TICKS", &primary.tasks.join(" "))],
        )?;
        self.pushed.set(rc == 0 || rc == MERGED);
        let landed = if named.is_empty() {
            "the work".to_owned()
        } else {
            named.join(" ")
        };
        if rc == MERGED {
            // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.reasoned_escape
            // pushed, with other sessions' edits merged into files it touched: what it pushed stands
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
