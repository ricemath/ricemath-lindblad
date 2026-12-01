//! Executable README examples and coverage of the crate-root function index.

#[cfg(test)]
mod common;

#[test]
fn readme_function_index_covers_root_exports() {
    // Given the root exports, when a reader scans the index, then every function has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, exports)) = line.trim_end_matches(';').split_once("::") else {
            continue;
        };
        if ["pub use complex", "pub use error", "pub use float", "pub use model", "pub use types"]
            .contains(&module)
        {
            continue;
        }
        for name in exports.trim_matches(['{', '}']).split(", ") {
            assert_eq!(readme.matches(&format!("| `{name}` | ")).count(), 1);
        }
    }
}
