// A BUILDER'S SCRATCH FILES (497 T81): the one form of their place, for the brief that prints it and the guard that opens it.

// The place of a builder's scratch files for its task `task` of `feature`, the opening of their path (`/tmp/497-t81-`): the brief
// prints it, builder-confine opens it and the landing's sweep takes what it names (497 T81). It names the feature too, so builders of
// two features' T01 never share a file (473 T05); a repair's task names its feature already (`464:T169`: `/tmp/464-t169-`).
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
// GUARD_EDIT_OK: 497 T81 - one form of a builder's scratch prefix, the brief's and the guard's
#[must_use]
pub fn scratch(feature: &str, task: &str) -> String {
    let named = if task.contains(':') {
        task.replace(':', "-")
    } else {
        format!("{feature}-{task}")
    };
    format!("/tmp/{}-", named.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::scratch;

    // 497 T81: catches a prefix two features' tasks share, and a repair's task read as its feature's.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    #[test]
    fn a_task_s_scratch_names_its_feature_and_a_repair_s_the_feature_it_repairs() {
        assert_eq!(scratch("497", "T81"), "/tmp/497-t81-");
        assert_eq!(scratch("main", "464:T169"), "/tmp/464-t169-");
        assert_eq!(scratch("main", "r12"), "/tmp/main-r12-");
    }
}
