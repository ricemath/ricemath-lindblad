//! Reads the release workflows: each `$LIB_` name is defined, and each job installs the tools it calls.
//! The packaged crate has no `.github/` folder: then the test prints a message and passes.

use std::fs;
use std::path::Path;

/// One job: its name and its text.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_name = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_name {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        if s == 0 || !(b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_') {
            names.push(text[s..e].to_string());
        }
        i = e;
    }
    names
}

/// Problems found in one workflow text. Empty when the workflow is sound.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let body: String = text
        .lines()
        .filter(|l| !is_comment(l))
        .collect::<Vec<_>>()
        .join("\n");
    // Names defined: `  LIB_X:` in an env block.
    for name in lib_names(&body) {
        let def = format!("{name}:");
        let defined = body.lines().any(|l| l.trim_start().starts_with(&def));
        if !defined {
            out.push(format!("{file}: {name} is used and not defined"));
        }
    }
    for (job, jt) in jobs(&body) {
        let installs_cpanm = jt.contains("install -y cpanminus") && jt.contains("PERL5LIB=");
        let first_cpanm = jt
            .lines()
            .position(|l| l.trim_start().starts_with("cpanm "));
        if let Some(pos) = first_cpanm {
            let before: Vec<&str> = jt.lines().take(pos).collect();
            let before = before.join("\n");
            if !(before.contains("install -y cpanminus") && before.contains("PERL5LIB=")) {
                out.push(format!(
                    "{file}: job {job} calls cpanm with no earlier install and PERL5LIB"
                ));
            }
            let _ = installs_cpanm;
        }
        if let Some(pos) = jt
            .lines()
            .position(|l| l.contains("-m pytest") || l.trim_start().starts_with("pytest "))
        {
            let before: Vec<&str> = jt.lines().take(pos).collect();
            if !before.join("\n").contains("install") || !before.join("\n").contains("pytest") {
                out.push(format!(
                    "{file}: job {job} calls pytest with no earlier install"
                ));
            }
        }
        let uses_java = jt.lines().any(|l| {
            let t = l.trim_start();
            t.starts_with("javac ")
                || t.starts_with("java ")
                || t.starts_with("mvn ")
                || t.contains("run: mvn ")
        });
        if uses_java && !jt.contains("actions/setup-java@") {
            out.push(format!(
                "{file}: job {job} uses java, javac or mvn with no setup-java step"
            ));
        }
        if jt.contains("JAVA_HOME_") {
            out.push(format!(
                "{file}: job {job} uses a JAVA_HOME_ name of the machine"
            ));
        }
    }
    out
}

#[test]
fn workflows_define_and_install_what_they_call() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows");
    if !dir.is_dir() {
        eprintln!("skipped: .github/workflows is not in this package");
        return;
    }
    let mut all = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read workflow");
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        all.extend(problems(&name, &text));
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let p = problems("t.yml", text);
    assert_eq!(p, vec!["t.yml: LIB_B is used and not defined".to_string()]);
}

#[test]
fn cpanm_without_install_and_java_without_setup_fail() {
    let text = "jobs:\n  j:\n    steps:\n      - run: |\n          cpanm --notest X\n          mvn package\n";
    let p = problems("t.yml", text);
    assert_eq!(p.len(), 2, "{p:?}");
}
