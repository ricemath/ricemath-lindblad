//! Plain-language openings and reading links across the public Rust API.
#[cfg(test)]
mod common;
mod tool_present;

#[test]
fn every_public_function_has_an_opening_use_case_and_related_reading() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    // Given the public API, when rustdoc is inspected, then openings and related reading exist.
    let program = r"
import pathlib
import re
import runpy

check = runpy.run_path('tools/lint/check_fn_docs.py')
count = 0
for path in sorted(pathlib.Path('src').rglob('*.rs')):
    # Generated forms inherit the documentation of their plain function.
    if 'generated' in path.relative_to('src').parts:
        continue
    source = path.read_text()
    code = check['mask_non_code'](source)
    declarations = list(check['FUNCTION'].finditer(code))
    if path.name == 'float.rs':
        trait_end = source.index('\nmacro_rules!')
        declarations += list(re.finditer(r'\bfn\s+(\w+)', code[:trait_end]))
    for match in declarations:
        docs = check['attached_docs'](source, code, match.start())
        first = '\n'.join(docs).split('\n# ', 1)[0].split('\n\n', 1)[0]
        name = f'{path}:{match[1]}'
        assert first and not first.startswith('# '), name + ': missing opening'
        assert re.search(r'\bUse\b', first), name + ': missing opening use case'
        text = '\n'.join(docs)
        related = re.split(r'^# (?:See also|How it fits)\s*$', text, flags=re.M)
        assert len(related) > 1, name + ': missing related calls'
        related = re.split(r'^# ', related[1], flags=re.M)[0]
        assert re.search(r'\[`[^`]+`\]', related), name + ': missing intra-doc link'
        assert 'Reading:' in related, name + ': missing reading label'
        assert 'https://en.wikipedia.org/wiki/' in related, name + ': missing reading link'
        assert 'Use ' in related or 'use ' in related, name + ': missing relationship'
        count += 1
assert count >= 80, count
print(f'{count} public functions have opening use cases and related reading')
";
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", program])
        .output()
        .expect("run standard-library rustdoc inspection");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
