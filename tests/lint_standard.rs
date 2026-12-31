//! Regression checks for lint standard v1 and failures of its optional Ruff subprocess.

#[cfg(test)]
mod common;

#[cfg(unix)]
mod checker {
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Repository(PathBuf);

    impl Repository {
        fn new() -> Self {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            let path = root.join("target").join(format!(
                "lint-regression-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            for name in [
                "Cargo.toml",
                "src/lib.rs",
                "src/simd.rs",
                "src/float.rs",
                "src/number.rs",
                "examples/validation_report.rs",
                ".cargo/config.toml",
                "tools/lint/check_lints.py",
                "tools/lint/clippy.toml",
                "tools/lint/ruff.toml",
                "tools/lint/ruff-baseline.toml",
                "tools/lint/clang-tidy.yaml",
                "tools/lint/tsconfig.lint.json",
            ] {
                let destination = path.join(name);
                fs::create_dir_all(destination.parent().unwrap()).unwrap();
                fs::copy(root.join(name), destination).unwrap();
            }
            let shown = Command::new("python3")
                .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
                .current_dir(root)
                .output()
                .unwrap();
            assert!(shown.status.success(), "tools/parts.py --show failed");
            fs::write(path.join("tools/lint/baseline.txt"), shown.stdout).unwrap();
            Self(path)
        }

        fn run(&self, self_test: bool) -> Output {
            let mut command = Command::new("python3");
            command
                .arg("-I")
                .arg(self.0.join("tools/lint/check_lints.py"));
            if self_test {
                command.arg("--self-test");
            }
            let path = std::env::join_paths(
                [self.0.join("bin")]
                    .into_iter()
                    .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
            )
            .unwrap();
            command.env("PATH", path).output().unwrap()
        }

        fn fake_ruff(&self, body: &str) {
            let bin = self.0.join("bin");
            fs::create_dir_all(&bin).unwrap();
            let executable = bin.join("ruff");
            fs::write(&executable, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(executable, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    impl Drop for Repository {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn require_success(output: &Output) {
        assert!(
            output.status.success(),
            "stdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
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

    #[test]
    fn self_test_accepts_config_and_rejects_weakened_rules() {
        if !python_available() {
            return;
        }
        // Given the prescribed config, when its self-test runs, then mutations are rejected.
        let repository = Repository::new();
        require_success(&repository.run(true));
    }

    #[test]
    fn ruff_execution_failure_cannot_pass_as_an_empty_baseline() {
        if !python_available() {
            return;
        }
        // Given no Ruff findings, when Ruff fails, then the checker reports a fault.
        let repository = Repository::new();
        fs::write(
            repository.0.join("tools/lint/ruff-baseline.toml"),
            "extend = \"ruff.toml\"\n[lint.extend-per-file-ignores]\n",
        )
        .unwrap();
        repository.fake_ruff("printf '[]'; exit 0");
        require_success(&repository.run(false));
        for body in ["exit 2", "printf '[]'; exit 2", "printf 'invalid'; exit 0"] {
            repository.fake_ruff(body);
            let output = repository.run(false);
            assert!(
                !output.status.success(),
                "Ruff failure was accepted: {body}"
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains("check_lints: ruff:"));
        }
    }
}
