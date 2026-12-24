//! Checks the C release workflow and its documentation as text.

use std::fs;

fn read(rel: &str) -> String {
    let p = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&p).unwrap_or_default()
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

#[test]
fn workflow_has_ten_matrix_entries_and_levels() {
    let wf = read(".github/workflows/c-release.yml");
    assert_eq!(wf.matches("\n          - target: ").count(), 10);
    assert_eq!(wf.matches("level: baseline").count(), 6);
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for lv in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("          - target: {t}\n");
            let found = wf.split(&entry).skip(1).any(|r| {
                r.lines()
                    .take(4)
                    .any(|l| l.trim() == format!("level: {lv}"))
            });
            assert!(found, "{t} {lv}");
        }
    }
    assert!(wf.contains("target: aarch64-pc-windows-msvc"));
    assert!(wf.contains("os: windows-11-arm"));
    assert!(
        wf.contains("-C target-cpu=${LEVEL} -C target-feature=-fma")
            || wf.contains("-C target-cpu=$LEVEL -C target-feature=-fma")
    );
    assert!(!wf.contains("target-cpu=native"));
    assert!(wf.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!wf.contains("-eq 5"));
    assert!(wf.contains("-arch=$arch -host_arch=$arch"));
    assert!(wf.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(wf.contains("RICEMATH_LINDBLAD_LIB"));
    assert!(wf.contains("built and not run"));
}

#[test]
fn docs_list_archives_normal_first() {
    let d = read("docs/c-api.md");
    let normal = d.find("| Normal").or_else(|| d.find("baseline | Normal"));
    let level = d.find("-x86-64-v3` |");
    assert!(normal.is_some() && level.is_some() && normal < level);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
