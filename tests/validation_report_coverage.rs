//! Every documented function is in the validation report, or in `NOT_IN_REPORT` with a reason.

const PAGE: &str = include_str!("../docs/pages/functions.md");
const REPORT: &str = include_str!("../docs/validation-report.json");

/// Documented functions with no reference rows. A name here must not be in the report.
/// The `Model` methods are accessors and checks of the constructor; they are tested by
/// properties and error cases, not by reference values.
const NOT_IN_REPORT: [(&str, &str); 6] = [
    (
        "Model::new",
        "constructor: checked by input-error and property tests, no reference rows",
    ),
    ("Model::dim", "accessor: no reference rows"),
    ("Model::jump_count", "accessor: no reference rows"),
    ("Model::hamiltonian", "accessor: no reference rows"),
    ("Model::jump", "accessor: no reference rows"),
    ("Model::rate", "accessor: no reference rows"),
];

/// The names of the `###` sections of the function reference.
fn documented() -> Vec<&'static str> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .collect()
}

/// The function keys of the report (a line that starts with a quoted name).
fn reported() -> Vec<&'static str> {
    REPORT
        .lines()
        .filter_map(|l| l.strip_prefix('"'))
        .filter_map(|l| l.split_once("\": "))
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_listed_with_a_reason() {
    // Given the function reference, when its sections are read, then each is accounted for.
    let (docs, report) = (documented(), reported());
    assert!(docs.len() >= 41, "too few sections: {}", docs.len());
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().find(|(n, _)| n == name);
        let in_report = report.contains(name);
        assert!(
            in_report || listed.is_some_and(|(_, why)| !why.trim().is_empty()),
            "{name} is neither in the report nor in NOT_IN_REPORT with a reason"
        );
    }
}

#[test]
fn a_name_in_both_places_and_unknown_names_are_errors() {
    // Given the list and the report, when compared, then no name is in both and none is stale.
    let (docs, report) = (documented(), reported());
    for (name, why) in NOT_IN_REPORT {
        assert!(
            !report.contains(&name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(
            docs.contains(&name),
            "{name} in NOT_IN_REPORT has no section"
        );
        assert!(!why.trim().is_empty(), "{name} has no reason");
    }
    for name in &report {
        assert!(docs.contains(name), "report entry {name} has no section");
    }
}

#[test]
fn the_report_is_sorted_and_has_both_precisions() {
    // Given the report, when read, then keys are sorted and each has f32 and f64.
    let report = reported();
    assert!(report.windows(2).all(|p| p[0] < p[1]));
    let both = REPORT
        .lines()
        .filter(|l| l.contains("\"f32\": {") && l.contains("\"f64\": {"));
    assert_eq!(both.count(), report.len());
}

#[test]
fn the_readme_states_the_number_of_functions_of_the_report_correctly() {
    // Given the README, when it names a count of report functions, then the count is true.
    let readme = include_str!("../README.md");
    let line = readme
        .lines()
        .find(|l| l.contains("validation-report.json") && l.contains("covers"))
        .expect("README sentence about the report");
    let count = reported().len();
    assert!(line.contains(&format!("covers all {count} ")), "{line}");
}

#[path = "api_names.rs"]
mod api_names;
#[test]
fn every_plain_function_has_a_report_or_a_factual_gap() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let gaps = std::fs::read_to_string(root.join("docs/validation-gaps.tsv")).unwrap();
    for name in api_names::plain_functions() {
        let gap = gaps
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once('\t'))
            .any(|(key, reason)| key == name && !reason.trim().is_empty());
        assert!(
            reported().contains(&name.as_str()) || gap,
            "validation report lacks {name}"
        );
    }
}
