//! The packages of the repository state the crate version, and the gate refuses a different
//! Python version.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = env!("CARGO_PKG_VERSION");
const STEP: &str = "step \"Python package version equals the crate version";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The packaged crate has no `python/` folder and no gate; these tests are for the repository.
fn in_repository() -> bool {
    root().join("python/pyproject.toml").is_file()
}

/// True when `python3` runs. The tests of the repository tools skip when it does not.
fn python_available() -> bool {
    let ok = Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !ok {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("SKIP: python3 is not available, so the repository tool test cannot run");
    }
    ok
}
fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

/// The Python program of the version step, as `tools/gate.sh` holds it.
fn gate_check() -> String {
    let gate = read("tools/gate.sh");
    let (_, step) = gate.split_once(STEP).unwrap();
    let (_, heredoc) = step.split_once("<<'PYEOF'").unwrap();
    let (_, body) = heredoc.split_once('\n').unwrap();
    let (program, _) = body.split_once("\nPYEOF\n").unwrap();
    program.to_owned()
}

/// Runs the gate check on a tree with the root manifest and the given pyproject text.
fn check_passes(name: &str, pyproject: &str) -> bool {
    let tree: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(tree.join("python")).unwrap();
    fs::write(tree.join("Cargo.toml"), read("Cargo.toml")).unwrap();
    fs::write(tree.join("python/pyproject.toml"), pyproject).unwrap();
    Command::new("python3")
        .args(["-I", "-c", &gate_check()])
        .current_dir(tree)
        .status()
        .unwrap()
        .success()
}

#[test]
fn gate_check_fails_when_the_python_version_differs() {
    if !python_available() {
        return;
    }
    if !in_repository() {
        return;
    }
    let pyproject = read("python/pyproject.toml");
    let line = format!("\nversion = \"{CRATE}\"");
    assert!(pyproject.contains(&line));
    assert!(check_passes("version-same", &pyproject));
    let other = pyproject.replace(&line, "\nversion = \"9.9.9\"");
    assert!(!check_passes("version-differs", &other));
    let none = pyproject.replace(&line, "");
    assert!(!check_passes("version-missing", &none));
}

#[test]
fn every_manifest_and_lock_entry_states_the_crate_version() {
    if !in_repository() {
        return;
    }
    let line = format!("\nversion = \"{CRATE}\"\n");
    for path in [
        "Cargo.toml",
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
        "python/pyproject.toml",
    ] {
        assert!(read(path).contains(&line), "{path}");
    }
    assert!(read("CITATION.cff").contains(&format!("\nversion: {CRATE}\n")));
    for (path, names) in [
        (
            "Cargo.lock",
            &[
                "ricemath-lindblad",
                "ricemath-lindblad-capi",
                "ricemath-lindblad-wasm",
            ][..],
        ),
        (
            "python/pyo3/Cargo.lock",
            &["pyrmathlindblad-native-pyo3", "ricemath-lindblad"][..],
        ),
    ] {
        let lock = read(path);
        for name in names {
            let entry = format!("name = \"{name}\"{line}");
            assert!(lock.contains(&entry), "{path}: {name}");
        }
    }
}
