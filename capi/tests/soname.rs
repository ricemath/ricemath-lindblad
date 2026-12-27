//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full
//! path records only the short name, so it finds the library where it is installed.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

const SHORT: &str = "libricemath_lindblad_capi.so";

/// The debug target folder of the workspace (the test binary sits in a build folder, so it is not used).
fn target_profile_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir).join("debug"),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target")
            .join("debug"),
    }
}

/// Builds the cdylib if it is not in the target folder yet, and returns its path.
fn shared_library() -> PathBuf {
    let profile = target_profile_dir();
    let lib = profile.join(SHORT);
    if !lib.exists() {
        let cargo = env!("CARGO");
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let status = Command::new(cargo)
            .args(["build", "--offline", "--lib", "--manifest-path"])
            .arg(&manifest)
            .status();
        assert!(
            status.as_ref().is_ok_and(ExitStatus::success),
            "building the C library failed: {status:?}"
        );
    }
    assert!(lib.exists(), "missing {}", lib.display());
    lib
}

/// The text that `readelf -d` prints for `file`: its dynamic section entries.
fn dynamic_entries(file: &Path) -> String {
    let out = Command::new("readelf").arg("-d").arg(file).output();
    assert!(
        out.as_ref().is_ok_and(|o| o.status.success()),
        "readelf -d failed on {}: {out:?}",
        file.display()
    );
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn soname_of(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let rest = l.split("Library soname: [").nth(1)?;
        Some(rest.split(']').next()?.to_string())
    })
}

fn needed_of(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split("Shared library: [").nth(1))
        .filter_map(|r| r.split(']').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = shared_library();
    let text = dynamic_entries(&lib);
    assert_eq!(
        soname_of(&text).as_deref(),
        Some(SHORT),
        "SONAME of {}",
        lib.display()
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    let made = std::fs::create_dir_all(&dir);
    assert!(made.is_ok(), "temp folder: {made:?}");
    let exe = dir.join("smoke");
    let smoke = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(&include)
        .arg(&smoke)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status();
    assert!(
        status.as_ref().is_ok_and(ExitStatus::success),
        "linking smoke.c with the full path failed: {status:?}"
    );
    let needed = needed_of(&dynamic_entries(&exe));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == SHORT),
        "NEEDED {needed:?} has no {SHORT}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED {needed:?} has a path"
    );
}
