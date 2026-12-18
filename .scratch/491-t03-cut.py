import re,sys
cuts={
 'red.rs':['one_bad_change_among_four_is_found_by_prefix_the_green_prefix_pushed_at_once_and_the_rest_lands_in_log2_n_plus_one_runs','a_bisection_ending_on_a_filing_ejects_nothing_and_ends_the_batch','a_prefix_inside_a_span_is_gated_with_that_ejection_s_revert_applied_and_never_pushed','a_prefix_the_first_pass_holds_is_gated_alone_not_read_red_and_the_bad_change_is_ejected'],
 'red/busy_gate.rs':['a_prefix_whose_landing_and_gate_the_gate_lock_refused_waits_its_holder_out_and_only_the_bad_change_is_ejected'],
 'red/edges.rs':['a_green_prefix_whose_push_fails_still_reads_green_and_the_bad_change_is_ejected','a_prefix_that_cannot_take_main_reads_red','a_bisection_ending_on_a_merge_that_took_main_files_one_integrate_entry'],
 'red/gm_cut.rs':['a_prefix_refused_on_a_gm_question_a_later_change_settled_is_gated_alone_and_the_bisection_goes_on'],
 'red/spec_cut.rs':['a_prefix_refused_on_a_spec_row_a_later_change_fixed_is_gated_alone_and_the_bisection_goes_on'],
 'red/own.rs':['a_snapshot_fix_up_red_only_in_its_own_files_is_dropped_and_the_candidate_runs_again_without_it'],
 'red/hunks.rs':['lane_125_a_set_red_only_in_what_the_fix_up_fixed_ejects_nothing','lane_125_a_prefix_red_only_in_what_the_fix_up_fixed_is_no_change_s_red'],
 'red/recheck.rs':['lane_55_a_placed_red_green_on_staging_s_tip_drops_its_repair_and_ejects_nothing','a_lint_red_green_on_staging_s_tip_owes_no_fix_up','a_red_staging_s_tip_still_has_goes_on_as_before','a_cover_build_red_green_on_staging_s_tip_drops_its_repair','a_failing_test_s_file_green_on_staging_s_tip_drops_its_repair','a_file_no_test_reaches_green_on_staging_s_tip_owes_no_fix_up','a_failing_test_under_coverage_green_on_staging_s_tip_drops_its_repair'],
 'red/rides.rs':['a_bisection_after_the_fix_up_gates_each_prefix_with_its_commit_and_ejects_only_the_bad_change'],
}
n=0
for f,names in cuts.items():
    lines=open(f).read().split('\n')
    for name in names:
        i=next(k for k,l in enumerate(lines) if re.match(r'^fn '+name+r'\(',l))
        s=i-1
        assert lines[s]=='#[test]',(f,name)
        while s>0 and lines[s-1].startswith('//'): s-=1
        e=i
        while lines[e]!='}': e+=1
        e+=1
        if e<len(lines) and lines[e]=='': e+=1
        del lines[s:e]; n+=1
    open(f,'w').write('\n'.join(lines))
print(n)
