//! Each plain public name is pinned and exercised at its input edges.
#[cfg(test)]
mod common;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
const PREFIX: &str = "rm_lindblad_";
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];
fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap_or_default()
}
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}
pub(crate) fn plain_functions() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let header: String = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let mut register = read("docs/bibliography/functions.toml");
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/bibliography/functions.d");
    for file in fs::read_dir(parts).into_iter().flatten().flatten() {
        register += &fs::read_to_string(file.path()).unwrap();
    }
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let mut all: BTreeSet<String> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .map(ToString::to_string)
        .collect();
    // The register permits Type::*; read inherent methods as well so wildcard entries cannot hide them.
    for module in ["complex", "model"] {
        for line in read(&format!("src/{module}.rs")).lines() {
            if let Some(rest) = line
                .trim()
                .strip_prefix("pub fn ")
                .or_else(|| line.trim().strip_prefix("pub const fn "))
            {
                all.insert(
                    rest.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap()
                        .to_string(),
                );
            }
        }
    }
    all.iter()
        .filter(|name| {
            !FORMS.iter().any(|form| {
                name.strip_suffix(form)
                    .is_some_and(|base| all.contains(base))
            })
        })
        .cloned()
        .collect()
}
fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}
#[test]
fn each_function_has_a_pin_and_an_edge_test() {
    // Report coverage is checked in validation_report_coverage.rs.
    for what in ["tests/plain_api.rs", "tests/edge_inputs.rs"] {
        let lost = missing(&read(what));
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}
#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}
