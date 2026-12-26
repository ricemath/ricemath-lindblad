//! Checks that release-ci.yml tests the unpacked crate package in each of its three jobs.

use std::fs;

fn workflow() -> String {
    let p = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(&p).unwrap_or_default()
}

/// The text of the job `name` (a two-space-indented key) up to the next job.
fn job(wf: &str, name: &str) -> String {
    let head = format!("  {name}:");
    let mut inside = false;
    let mut out = String::new();
    for l in wf.lines() {
        if l == head {
            inside = true;
            continue;
        }
        if inside && l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':') {
            break;
        }
        if inside {
            out.push_str(l);
            out.push('\n');
        }
    }
    assert!(inside, "job {name} is missing");
    out
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let wf = workflow();
    for name in ["native", "musl", "emulated"] {
        let text = job(&wf, name);
        assert!(text.contains("cargo package"), "{name}: no cargo package");
        assert!(
            text.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            text.contains("package-test"),
            "{name}: no package-test target folder"
        );
        assert!(text.contains("unpacked"), "{name}: no unpacked folder");
    }
    assert!(job(&wf, "emulated").contains("cross test --release --target"));
    assert!(job(&wf, "emulated").contains("CROSS_CONFIG"));
    assert!(job(&wf, "native").contains("cargo test --release)"));
    assert!(job(&wf, "musl").contains("cargo test --release)"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let wf = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&wf, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let text = job(&workflow(), "native");
    assert!(text.contains("cygpath -u"), "no cygpath");
    assert!(
        text.contains("RUNNER_OS\" = Windows"),
        "cygpath is not limited to Windows"
    );
}

#[test]
fn cross_config_has_the_qemu_runners() {
    let p = format!("{}/../.github/cross.toml", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(&p).unwrap_or_default();
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = text
            .find(&format!("[target.{target}]"))
            .expect("target table");
        assert!(
            text[at..]
                .lines()
                .nth(1)
                .is_some_and(|l| l == "runner = \"native\""),
            "{target}"
        );
    }
}
