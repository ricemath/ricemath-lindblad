//! Checks the C user page docs/c-api.md: one section per public function, all seven fields, no internal terms.

use std::fs;

fn read(rel: &str) -> String {
    let p = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&p).unwrap_or_default()
}

/// Names of the public C functions of the header, without the `_f32` forms.
fn public_names() -> Vec<String> {
    let mut out = Vec::new();
    let header = read("capi/include/ricemath_lindblad.h");
    for part in header.split("rm_lindblad_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        // Number forms share the plain operation's section and the Number types section.
        if name.ends_with("_ratio") || name.ends_with("_i64") {
            let base = name
                .rsplit_once('_')
                .map_or(name.as_str(), |(base, _)| base);
            assert!(header.contains(&format!("rm_lindblad_{base}(")));
            continue;
        }
        if part[name.len()..].starts_with('(') && !name.ends_with("_f32") && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// The text of the `###` section with the title `title`.
fn section(page: &str, title: &str) -> Option<String> {
    let head = format!("### `{title}`\n");
    let start = page.find(&head)?;
    let rest = page.get(start + head.len()..)?;
    let end = rest
        .find("\n## ")
        .into_iter()
        .chain(rest.find("\n### "))
        .min()
        .unwrap_or(rest.len());
    Some(rest.get(..end)?.to_string())
}

#[test]
fn page_has_the_required_frame() {
    let d = read("docs/c-api.md");
    assert!(d.starts_with("# "));
    let order = [
        "**Languages:**",
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Technical notes",
    ];
    let mut at = 0;
    for h in order {
        let p = d.get(at..).and_then(|s| s.find(h));
        assert!(p.is_some(), "missing or out of order: {h}");
        at += p.unwrap_or(0);
    }
    assert!(
        d.contains("[C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md)")
    );
    assert!(d.contains("**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library."));
    assert!(d.trim_end().ends_with("<!-- user-page -->"));
    assert!(d.contains("compiles as C++11"));
}

#[test]
fn page_has_no_internal_terms() {
    let d = read("docs/c-api.md");
    let body = d.split("\n## Technical notes").next().unwrap_or("");
    for b in [
        "## Status",
        "## Why this route",
        "## Lint and tests",
        "PLAN.md",
        "dev-0",
        "mutants",
        "fixture",
        "route O",
        "route X",
        "names no overlap",
    ] {
        assert!(!body.contains(b), "banned text: {b}");
    }
}

#[test]
fn every_function_has_all_seven_fields() {
    let d = read("docs/c-api.md");
    let names = public_names();
    assert!(
        names.len() >= 44,
        "header lists too few functions: {}",
        names.len()
    );
    for n in names {
        let title = if matches!(n.as_str(), "error_kind" | "error_kind_name" | "version") {
            format!("rm_lindblad_{n}")
        } else {
            n.clone()
        };
        let s = section(&d, &title);
        assert!(s.is_some(), "no section for {n}");
        let s = s.unwrap_or_default();
        for f in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(s.contains(f), "{n}: missing {f}");
        }
        assert!(
            s.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{n}: no inputs table"
        );
        assert!(
            s.contains("```c") && s.contains("```text"),
            "{n}: no example and output"
        );
    }
}
