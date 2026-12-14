//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_languages_and_description() {
    // Given the README, when its start is read, then the name, the Languages line and a plain
    // description of the library come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-lindblad"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or("");
    assert!(languages.starts_with("**Languages:** [Rust]("), "{languages}");
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or("");
    assert!(intro.contains("small quantum system"), "{intro}");
    let install = heading_position("## Install");
    assert!(install.is_some_and(|line| line > 4));
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when the headings are found, then they are in the order of the page plan.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let line = heading_position(heading);
        assert!(line.is_some(), "missing {heading}");
        let line = line.unwrap_or(0);
        assert!(line > last, "{heading} is out of order");
        last = line;
    }
    assert!(README.contains("cargo add ricemath-lindblad"));
    assert!(README.contains("ricemath-lindblad = \"0.1\""));
    assert!(heading_position("## Other languages").is_none());
}

#[test]
fn readme_ends_with_footer_and_page_mark() {
    // Given the README, when its end is read, then the footer and the page-check mark are there.
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    for text in [
        "https://justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice.",
        "MIT licence",
        "Apache Licence 2.0",
    ] {
        assert!(README.contains(text), "footer lacks {text:?}");
    }
    assert!(README.contains("/issues"));
}

#[test]
fn readme_has_release_notes_with_dates() {
    // Given the README, when its release notes are read, then they list the releases with dates,
    // newest first, and link to the full CHANGELOG.md.
    let notes = README
        .split_once("\n## Release notes\n")
        .map_or("", |(_, tail)| tail);
    let notes = notes.split("\n## ").next().unwrap_or("");
    let unreleased = notes.find("### Unreleased");
    let second = notes.find("### 0.1.1 (2026-12-08)");
    let first = notes.find("### 0.1.0 (2026-12-08)");
    assert!(unreleased < second && second < first && unreleased.is_some());
    assert!(notes.contains("blob/main/CHANGELOG.md"));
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
        "not yet published",
        "Status:",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is absolute or a `#` link of the page.
    let base = "https://github.com/ricemath/ricemath-lindblad/";
    for target in README
        .split("](")
        .skip(1)
        .filter_map(|t| t.split(')').next())
    {
        let good = target.starts_with('#')
            || target.starts_with(base)
            || target.starts_with("https://justanyone.com");
        assert!(good, "link {target}");
    }
}

#[test]
fn readme_each_function_section_has_all_parts() {
    // Given the README, when each function section is read, then it has plain words, call, inputs,
    // result, errors, example and method in this order.
    let parts = [
        "**In plain words:**",
        "**Call:**",
        "**Inputs:**",
        "**Result:**",
        "**Errors:**",
        "**Example:**",
        "**Method:**",
    ];
    let functions = README
        .split_once("\n## Functions\n")
        .map_or("", |(_, tail)| tail)
        .split("\n## Errors\n")
        .next()
        .unwrap_or("");
    let sections: Vec<_> = functions.split("\n### `").skip(1).collect();
    assert!(sections.len() >= 47, "{} sections", sections.len());
    for section in sections {
        let name = section.lines().next().unwrap_or("");
        let mut last = 0;
        for part in parts {
            let found = section.find(part);
            assert!(found.is_some(), "{name} lacks {part}");
            let at = found.unwrap_or(0);
            assert!(at >= last, "{name}: {part} is out of order");
            last = at;
        }
    }
}
