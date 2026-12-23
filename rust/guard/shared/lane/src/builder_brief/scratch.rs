// Where a builder's scratch files go, in the one form that the brief prints and the guard opens.

// How the path of a builder's scratch files opens for its task `task` of `feature` (`/tmp/497-t81-`): the brief prints it, the builder
// confinement opens it and the landing's sweep removes what it names. It names the feature too, so that builders of two features' T01 never
// share a file; a repair's task names its feature already (`464:T169`: `/tmp/464-t169-`).
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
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

    // Catches a prefix that two features' tasks share, and a repair's task read as its feature's.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    #[test]
    fn a_task_s_scratch_names_its_feature_and_a_repair_s_the_feature_it_repairs() {
        assert_eq!(scratch("497", "T81"), "/tmp/497-t81-");
        assert_eq!(scratch("main", "464:T169"), "/tmp/464-t169-");
        assert_eq!(scratch("main", "r12"), "/tmp/main-r12-");
    }
}
