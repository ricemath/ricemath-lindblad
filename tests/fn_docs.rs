//! Regression checks for the public-function rustdoc gate.
#[cfg(test)]
mod common;

use std::process::Command;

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
fn public_function_sections_and_edge_cases() {
    if !python_available() {
        return;
    }
    // Given declarations, when checked, then only attached, unfenced sections count.
    let program = r##"
import runpy
check = runpy.run_path('tools/lint/check_fn_docs.py')['check_source']
docs = '/// # Usage\n/// # Examples\n/// # See also\n'
assert check(docs + 'pub fn good() {}') == []
for heading in ('Usage', 'Examples', 'See also'):
    faults = check(docs.replace('/// # ' + heading + '\n', '') + 'pub fn bad() {}')
    assert faults == [(3, 'bad', [heading])], faults
assert check('pub fn bare() {}') == [(1, 'bare', ['Usage', 'Examples', 'See also'])]
assert check(docs + 'pub fn fallible() -> Result<(), Error> {}') == [(4, 'fallible', ['Errors'])]
assert check(docs + '/// # Errors\n#[inline]\npub fn good<T>(\n x: T,\n) -> core::result::Result<T, Error> {}') == []
assert check(docs + '#[must_use]\npub const fn good() -> usize { 0 }') == []
assert check(docs + 'pub fn accepts_result(x: Result<(), Error>) {}') == []
assert check('pub(crate) fn internal() {}\nfn private() {}') == []
assert check('// pub fn fake() {}\n/* pub fn fake() {} */') == []
assert check('const TEXT: &str = r#"\npub fn fake() {}\n"#;') == []
assert check('/* outer /* inner */ pub fn fake() {} */') == []
assert check(docs + 'fn other() {}\npub fn bare() {}')[0][2] == ['Usage', 'Examples', 'See also']
assert check('/// ```rust\n' + docs + '/// ```\npub fn bare() {}')[0][2] == ['Usage', 'Examples', 'See also']
assert check(docs + '#[cfg_attr(\n feature = "std", inline\n)]\npub async fn good() {}') == []
assert check(docs + 'pub\nfn good() {}') == []
assert check(docs + 'pub unsafe extern "C" fn good() {}') == []
assert check(docs + 'pub fn r#type() {}') == []
assert check(docs + 'pub fn callback<F: Fn() -> Result<(), Error>>(f: F) {}') == []
assert check(docs + 'pub fn callback<F: Fn()>(f: F) -> Result<(), Error> {}')[0][2] == ['Errors']
"##;
    let result = Command::new("python3")
        .args(["-I", "-c", program])
        .output()
        .expect("run standard-library rustdoc checks");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn crate_public_function_docs_pass() {
    if !python_available() {
        return;
    }
    // Given the crate, when the gate checker runs, then every public function passes.
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .output()
        .expect("run public-function docs checker");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
