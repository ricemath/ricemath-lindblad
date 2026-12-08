//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when it is read, then the crate name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-lindblad"));
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or("");
    assert!(intro.contains("Lindblad master equation"), "{intro}");
}

#[test]
fn readme_install_example_and_citations_are_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations are in order.
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-lindblad"));
    assert!(README.contains("ricemath-lindblad = \"0.1\""));
    if let Some(other) = heading_position("## Other languages") {
        assert!(example < Some(other));
    }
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

#[test]
fn readme_other_languages_have_status_and_link() {
    // Given the README, when each language section is read, then it has a status and a link.
    let tail = README
        .split_once("\n## Other languages\n")
        .map(|(_, tail)| tail);
    assert!(tail.is_some(), "no Other languages section");
    let section = tail.unwrap_or("").split("\n## ").next().unwrap_or("");
    let headers = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "perl/"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (header, link) in headers {
        let found = section.lines().position(|line| line == header);
        assert!(found.is_some(), "missing {header}");
        let start = found.unwrap_or(0);
        assert!(start >= last, "{header} is out of order");
        last = start;
        let body: Vec<_> = section
            .lines()
            .skip(start + 1)
            .take_while(|line| !line.starts_with("### "))
            .collect();
        let body = body.join("\n");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(body.contains(&format!("]({link})")), "{header} has no link");
    }
}
