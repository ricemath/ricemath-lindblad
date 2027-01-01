//! Tests of `tools/bibliography.py` on a small sample tree (`tests/bibliography/sample/`).
//! Each case copies the sample, runs `--write`, changes one thing and expects `--check` to
//! fail with the name and what to write.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Runs the tool; returns (success, stderr). None when the tool or python3 is absent.
fn run(tree: &Path, flag: &str) -> Option<(bool, String)> {
    let tool = root().join("tools/bibliography.py");
    if !tool.is_file() {
        return None;
    }
    let out = Command::new("python3")
        .args(["-I"])
        .arg(tool)
        .args([flag, "--root"])
        .arg(tree)
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// A fresh written copy of the sample, or None when the tool cannot run here.
fn fresh(name: &str) -> Option<PathBuf> {
    // Names can repeat across parallel tests; keep each copy private to its caller.
    static NEXT_SAMPLE: AtomicUsize = AtomicUsize::new(0);
    let sample = NEXT_SAMPLE.fetch_add(1, Ordering::Relaxed);
    let process = std::process::id();
    let tree =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib_{name}_{process}_{sample}"));
    drop(fs::remove_dir_all(&tree));
    copy_tree(&root().join("tests/bibliography/sample"), &tree);
    let (ok, err) = run(&tree, "--write")?;
    assert!(ok, "--write failed: {err}");
    Some(tree)
}

fn edit(tree: &Path, file: &str, change: impl Fn(String) -> String) {
    let path = tree.join(file);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, change(text)).unwrap();
}

/// Given the sample changed by `change`, when the check runs, then it fails and says `needle`.
fn fails(name: &str, file: &str, change: impl Fn(String) -> String, needle: &str) {
    let Some(tree) = fresh(name) else { return };
    edit(&tree, file, change);
    let (ok, err) = run(&tree, "--check").unwrap();
    assert!(!ok, "{name}: the check passed");
    assert!(err.contains(needle), "{name}: {needle:?} not in {err}");
}

#[test]
fn samples_with_the_same_name_are_isolated() {
    // Given repeated sample names, when one copy changes, then the other still passes.
    let Some(first) = fresh("isolation") else {
        return;
    };
    let Some(second) = fresh("isolation") else {
        return;
    };
    assert_ne!(first, second, "each sample must have its own directory");
    edit(&first, "src/lib.rs", |text| {
        format!("{text}\npub fn delta() {{}}\n")
    });
    let (ok, err) = run(&first, "--check").unwrap();
    assert!(!ok, "the changed sample must fail");
    assert!(err.contains("delta: public function without an entry"));
    let (ok, err) = run(&second, "--check").unwrap();
    assert!(ok, "the other sample must remain unchanged: {err}");
}

#[test]
fn the_sample_passes_after_write() {
    // Given the sample, when --write and then --check run, then the check passes.
    let Some(tree) = fresh("pass") else { return };
    let (ok, err) = run(&tree, "--check").unwrap();
    assert!(ok, "{err}");
    let lib = fs::read_to_string(tree.join("src/lib.rs")).unwrap();
    assert!(lib.contains("/// # References"));
}

#[test]
fn a_function_without_entry_fails_and_is_named() {
    // Given a new public function with no entry, when the check runs, then it fails and names it.
    fails(
        "noentry",
        "src/lib.rs",
        |t| format!("{t}\n/// Three.\npub fn delta() {{}}\n"),
        "delta: public function without an entry",
    );
}

#[test]
fn an_open_function_must_be_in_the_gap_list() {
    // Given an incomplete function missing from the gap list, then the check fails.
    fails(
        "nogap",
        "docs/missing-citations.txt",
        |_| String::new(),
        "beta: not complete",
    );
}

#[test]
fn a_gap_name_must_be_in_first_gaps() {
    // Given a gap name not in first-gaps.txt, when the check runs, then it fails.
    fails(
        "firstgaps",
        "docs/bibliography/first-gaps.txt",
        |_| String::new(),
        "beta: not in docs/bibliography/first-gaps.txt",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    fails(
        "completegap",
        "docs/missing-citations.txt",
        |t| format!("{t}alpha\tx\n"),
        "alpha: complete but in docs/missing-citations.txt",
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    fails(
        "nosrc",
        "docs/bibliography/functions.toml",
        |t| {
            format!(
                "{t}\n[\"zeta\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n"
            )
        },
        "zeta: not in src/",
    );
}

#[test]
fn a_ref_with_no_work_fails() {
    fails(
        "nowork",
        "docs/bibliography/functions.toml",
        |t| t.replace("lamb1900", "nobody1"),
        "not in works.toml",
    );
}

#[test]
fn a_via_ref_without_via_fails() {
    fails(
        "novia",
        "docs/bibliography/functions.toml",
        |t| {
            t.replace(
                "locator = \"missing\", read = \"none\"",
                "locator = \"p. 1\", read = \"via\"",
            )
        },
        "read is via",
    );
}

#[test]
fn a_direct_ref_without_locator_fails() {
    fails(
        "nolocator",
        "docs/bibliography/functions.toml",
        |t| t.replace("read = \"none\"", "read = \"direct\""),
        "needs a locator",
    );
}

#[test]
fn a_missing_heading_fails() {
    fails(
        "noheading",
        "docs/bibliography/functions.toml",
        |t| t.replace("m.md#alpha", "m.md#nothing"),
        "heading missing",
    );
}

#[test]
fn a_changed_made_file_is_written_not_compared() {
    // Given a hand edit of works.bib, when the check runs, then it passes and writes the file again.
    let Some(tree) = fresh("made") else { return };
    let path = tree.join("docs/bibliography/works.bib");
    let good = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{good}% hand edit\n")).unwrap();
    let (ok, err) = run(&tree, "--check").unwrap();
    assert!(ok, "{err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), good);
}

#[test]
fn a_changed_rustdoc_fails() {
    // Given a hand edit of a generated `# References` line, when the check runs, then it fails.
    fails(
        "generated",
        "src/lib.rs",
        |t| {
            t.replacen(
                "/// # References",
                "/// # References\n///\n/// hand edit",
                1,
            )
        },
        "src/lib.rs: differs from `--write`",
    );
}

#[test]
fn a_spec_may_not_say_more_than_the_register() {
    fails(
        "spec",
        "spec/s.yaml",
        |t| t.replace("read: none", "read: direct"),
        "the register says less",
    );
}

#[test]
fn generated_forms_inherit_citations_but_handwritten_forms_need_entries() {
    let Some(tree) = fresh("generated") else {
        return;
    };
    fs::create_dir_all(tree.join("src/generated")).unwrap();
    fs::write(
        tree.join("src/generated/forms.rs"),
        "pub fn alpha_ratio() {}\npub fn alpha_f32() {}\n",
    )
    .unwrap();
    let (ok, err) = run(&tree, "--check").unwrap();
    assert!(ok, "generated forms must inherit citations: {err}");
    edit(&tree, "src/lib.rs", |text| {
        format!("{text}\npub fn delta_ratio() {{}}\n")
    });
    let (ok, err) = run(&tree, "--check").unwrap();
    assert!(!ok, "handwritten forms still require entries");
    assert!(
        err.contains("delta_ratio: public function without an entry"),
        "{err}"
    );
}

#[test]
fn interrupted_bibliography_write_preserves_the_previous_file() {
    // Given an existing output, when staging fails, then its previous text survives.
    let Some(tree) = fresh("interrupted") else {
        return;
    };
    let script = r#"
import importlib.util
import pathlib
import sys
from unittest.mock import patch
spec = importlib.util.spec_from_file_location("bibliography", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
path = pathlib.Path(sys.argv[2]) / "docs/bibliography/works.bib"
path.write_text(path.read_text(encoding="utf-8") + "% hand edit\n", encoding="utf-8")
before = path.read_bytes()
mode = path.stat().st_mode
original = pathlib.Path.write_text

def interrupted(target, text, **kwargs):
    original(target, "partial", **kwargs)
    raise OSError("interrupted write")

for flag in ("--write", "--check"):
    sys.argv = [sys.argv[1], flag, "--root", sys.argv[-1]]
    try:
        with patch.object(pathlib.Path, "write_text", interrupted):
            module.main()
    except OSError:
        pass
    else:
        raise AssertionError("write should fail")
    assert path.read_bytes() == before, "failed write replaced the previous output"
    assert not list(path.parent.glob("*.tmp")), "staging file was not cleaned up"
assert module.main() == 0
assert path.read_bytes() != before, "successful check should repair generated output"
assert path.stat().st_mode == mode, "replacement changed the file permissions"
modified = path.stat().st_mtime_ns
assert module.main() == 0
assert path.stat().st_mtime_ns == modified, "unchanged output should not be rewritten"
"#;
    let out = Command::new("python3")
        .args(["-I", "-c", script])
        .arg(root().join("tools/bibliography.py"))
        .arg(&tree)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "atomic output failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
