### {T} (what a link does not serve, for `.settings/`)

- **Serves**: FR-027, FR-023.
- **What changes**, each taking `.settings/` beside `docs/settings/`, which changes nothing while no such folder stands. Found on 2026-12-25; the task
  completes the list by `git grep`:
  - what reads a settings file out of a commit (`git show <commit>:docs/settings/...` fails past a link): `ci/switches.rs`, `core/cohort.rs`,
    `lane_dispatch/review/setting.rs`, `lane_tier/tiers/off_staging.rs`, `checks/gm_attributions.rs`, `checks/md_size.rs`,
    `process_checks/process_idents/settings.rs`. A commit from before the move is asked by the old path;
  - what adds or commits one by its path, which git refuses past a link: `setting.rs`, `make step-back-off` and `-on`, `records/features/archive/size_row.rs`,
    and the `make file-staged FILES=` that the messages name;
  - the guards, which would let the moved file be edited: `paths/guard_files.rs`, `paths/coordinator.rs`, `guard_file_hooks.rs`, `make_only_hooks.rs`;
  - what else compares a path's text: `comments/comment_form/only.rs`, `hand_in/confirmed.rs`, `lane_tier/snapshot/waits.rs`, `plan/checklist.rs`,
    `task_add/compiler.rs`, `procedure/close/scope.rs`, `cohort/push.rs`, `measure/preflight.rs`, `records/features/numbered.rs`,
    `queue/builder_queue/policy/kept.rs`, `scripts/gates/last-run.sh`, and the `reads` of the seven manifests that name the folder;
  - `.gitattributes`: the `merge=union` line of `known-seeds.txt`, given again for the new path.
- **Done**: tests, in a scratch tree with `.settings/` and the link: a knob set by `make tiers` is written, committed and read back from its commit; an
  edit by hand of the moved `switches.json` is refused; a change under `.settings/` counts as code wherever one under `docs/settings/` does.
