//! Structure, reading aids, and navigation of the public function reference.
#[cfg(test)]
mod common;

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn functions() -> Vec<(&'static str, &'static str)> {
    PAGE.split("\n### ")
        .skip(1)
        .filter_map(|part| part.split_once('\n'))
        .map(|(name, body)| (name, body.split("\n## ").next().unwrap_or(body)))
        .collect()
}

fn paragraph<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(label).map_or("", |(_, rest)| {
        rest.split("\n\n").next().unwrap_or(rest).trim()
    })
}

#[test]
fn every_function_explains_the_computation_in_order() {
    // Given the reference, when each function is read, then details precede its workflow.
    let sections = functions();
    assert_eq!(sections.len(), 47);
    for (name, body) in sections {
        let labels = [
            "**In plain words:**",
            "**More detail:**",
            "**How it fits:**",
            "**Inputs:**",
            "**Result:**",
            "**It fails when:**",
            "**Method:**",
        ];
        let mut remaining = body;
        for label in labels {
            assert_eq!(body.matches(label).count(), 1, "{name}: {label}");
            assert!(remaining.contains(label), "{name}: out of order {label}");
            remaining = remaining.split_once(label).map_or("", |(_, rest)| rest);
        }
        let detail = paragraph(body, "**More detail:**");
        assert!(
            (2..=6).contains(&detail.matches(". ").count().saturating_add(1)),
            "{name}"
        );
        assert!(detail.ends_with('.'), "{name}");
    }
}

#[test]
fn every_workflow_links_another_existing_function() {
    // Given each workflow, when its links are followed, then they reach another function.
    let sections = functions();
    let anchors: Vec<_> = sections
        .iter()
        .map(|(name, _)| name.to_lowercase().replace(':', ""))
        .collect();
    for (name, body) in &sections {
        let fit = paragraph(body, "**How it fits:**");
        assert!(
            (1..=3).contains(&fit.matches(". ").count().saturating_add(1)),
            "{name}"
        );
        let links: Vec<_> = fit
            .split("](#")
            .skip(1)
            .filter_map(|part| part.split_once(')').map(|(anchor, _)| anchor))
            .collect();
        assert!(!links.is_empty(), "{name}: missing function link");
        for anchor in links {
            assert!(
                anchors.iter().any(|target| target == anchor),
                "{name}: {anchor}"
            );
            assert_ne!(
                anchor,
                name.to_lowercase().replace(':', ""),
                "{name}: self-link"
            );
        }
    }
}

#[test]
fn reading_aids_and_hover_definitions_are_well_formed() {
    // Given reading aids, when inspected offline, then URLs and hover markup are complete.
    assert_eq!(
        PAGE.matches("<abbr title=\"").count(),
        PAGE.matches("</abbr>").count()
    );
    for part in PAGE.split("<abbr title=\"").skip(1) {
        let (title, rest) = part.split_once("\">").unwrap_or(("", ""));
        assert!(!title.is_empty());
        assert!(rest.contains("</abbr>"));
    }
    for part in PAGE.split("https://en.wikipedia.org/wiki/").skip(1) {
        let article = part.split_whitespace().next().unwrap_or("");
        assert!(!article.starts_with(')'));
        assert!(!article.contains("Special:"));
    }
    assert!(PAGE.contains("reading aids, not source citations"));
}

#[test]
fn numerical_methods_have_specific_reading_aids_and_limits() {
    // Given numerical methods, when details are inspected, then method and limits are explicit.
    for (name, body) in functions() {
        let detail = paragraph(body, "**More detail:**");
        let required = match name {
            "complex_expm" => ["Taylor", "16", "f32"],
            "evolve_adaptive" => ["Dormand", "local", "100000"],
            "hermitian_eigenvalues" | "hermitian_eigensystem" => ["Jacobi", "64", "rounding"],
            "steady_state" => ["Gaussian", "pivot", "unique"],
            "jump_trajectory" => ["bisection", "4096", "uniform"],
            _ => continue,
        };
        for term in required {
            assert!(detail.contains(term), "{name}: {term}");
        }
        assert!(detail.contains("https://en.wikipedia.org/wiki/"), "{name}");
    }
}
