// The guards by name, from the crates that hold them: seven family crates beside this one, and three of the shared crates
// (`l7r_event_log`, `l7r_hooks`, `l7r_set_down`), which hold six guards between them. `lib::guards` puts them in their fixed order.

#[cfg(test)]
mod case_tables;
pub use l7r_event_log::guards::event_log_hooks;
pub use l7r_guard_builders::guards::{
    builder_confine_hooks, builder_memory_hooks, builder_stop_hooks, last_run_hooks,
    pool_idle_hooks,
};
pub use l7r_guard_command_rules::guards::{
    context_cap_hooks, gate_hooks, gate_write_hooks, guard_file_hooks, make_only_hooks,
    no_poll_hooks, readme_hooks, shell_check_hooks, static_runs_hooks,
};
pub use l7r_guard_questions::guards::{escalation_hooks, wake_calls_hooks};
pub use l7r_guard_run_state::guards::{
    agent_stall_hooks, blocked_fetch_hooks, builder_pool_hooks, engine_freeze_hooks,
    finished_run_hooks, measure_hooks, new_file_hooks, pair_hooks, phase_source_hooks,
    stall_watchdog_hooks,
};
pub use l7r_guard_session::guards::{
    agent_model_hooks, agent_prefix_hooks, builder_brief_hooks, coordinator_hooks,
    foreground_hooks, review_round_hooks, workflow_hooks,
};
pub use l7r_guard_tree_rules::guards::{
    archive_first_hooks, batching_hooks, budget_change_hooks, check_bundle_hooks, checks_hooks,
    claims_file_hooks, discard_hooks, download_copy_hooks, gm_tree_hooks, ledger_hooks,
    main_tree_hooks, no_branch_hooks, record_edit_gate, record_edit_hooks, repo_safety_hooks,
    research_switch_hooks, source_block_hooks, spec_commit_hooks, wakeup_hooks,
};
pub use l7r_guard_upkeep::guards::{clone_sync_hooks, idle_tests_hooks, scratch_sweep_hooks};
pub use l7r_hooks::guards::{
    conflict_marker_hooks, feature_approval_hooks, house_style_hooks, listed_hooks,
};
pub use l7r_set_down::guards::set_down_hooks;
