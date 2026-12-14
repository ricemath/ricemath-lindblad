//! Checks the C release workflow and its documentation as text.

use std::fs;

fn read(rel: &str) -> String {
    let p = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// Lines of the `if:` key of the job `name` (a two-space-indented key).
fn job_if(wf: &str, name: &str) -> Option<String> {
    let head = format!("  {name}:");
    let mut inside = false;
    for l in wf.lines() {
        if l == head {
            inside = true;
        } else if inside && l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':') {
            return None;
        } else if inside && l.starts_with("    if:") {
            return Some(l.to_string());
        }
    }
    None
}

fn check_workflow(wf: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !wf.contains(t) {
            return Err(format!("trigger {t} missing"));
        }
    }
    for l in wf.lines().filter(|l| l.contains("uses:")) {
        let spec = l.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned: {l}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !wf.contains(t) {
            return Err(format!("target {t} missing"));
        }
    }
    if !wf.contains("SHA256SUMS.txt") {
        return Err("SHA256SUMS.txt missing".into());
    }
    if !wf.contains("\npermissions:\n  contents: read\n") {
        return Err("top-level read permission missing".into());
    }
    let cond = job_if(wf, "release").ok_or("release has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release is not gated on push".into());
    }
    if !cond.contains("refs/tags/v") || !cond.contains("refs/tags/c-v") {
        return Err("release is not gated on tags".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn workflow_fails_if_dispatch_can_release() {
    let wf = read(".github/workflows/c-release.yml").replace(
        "github.event_name == 'push' && ",
        "github.event_name == 'workflow_dispatch' || ",
    );
    assert!(check_workflow(&wf).is_err());
}

#[test]
fn workflow_fails_if_pin_removed() {
    let wf = read(".github/workflows/c-release.yml")
        .replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert!(check_workflow(&wf).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-lindblad/releases",
        "ricemath-lindblad-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(t), "missing {t}");
    }
}
