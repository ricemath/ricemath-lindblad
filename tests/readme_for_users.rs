//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_languages_and_description() {
    // Given the README, when its start is read, then name, Languages line and description precede Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-lindblad"));
    assert_eq!(lines.next(), Some(""));
    assert!(lines.next().unwrap_or("").starts_with("**Languages:**"));
    let install = heading_position("## Install").unwrap_or(0);
    let head: Vec<_> = README.lines().take(install).collect();
    assert!(
        head.iter()
            .any(|line| line.contains("Lindblad master equation")),
        "no description before Install"
    );
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when the headings are found, then they follow the planned order.
    let mut last = None;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_position(heading);
        assert!(at.is_some(), "missing {heading}");
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-lindblad"));
    assert!(README.contains("ricemath-lindblad = \"0.1\""));
    assert!(heading_position("## Other languages").is_none());
    assert!(!README.contains("not yet published"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about repository work or publish state occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}
