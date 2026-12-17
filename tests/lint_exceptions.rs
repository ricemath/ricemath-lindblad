//! The accepted `unsafe_code` exceptions of lint standard v1 in `src/simd.rs`.

#[cfg(test)]
mod common;

#[cfg(test)]
mod exceptions {
    use std::fs;
    use std::path::Path;

    fn read(name: &str) -> String {
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
    }

    #[test]
    fn simd_keeps_its_two_accepted_unsafe_code_exceptions() {
        // Given src/simd.rs, when its attributes are read without layout,
        // then only the AVX2 and NEON modules expect unsafe_code, each with a reason.
        let source: String = read("src/simd.rs")
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .flat_map(str::split_whitespace)
            .collect();
        assert_eq!(source.matches("unsafe_code").count(), 2);
        assert!(!source.contains("allow("));
        let parts: Vec<&str> = source
            .split(concat!("#[", "expect(unsafe_code,reason=\""))
            .collect();
        assert_eq!(parts.len(), 3);
        for (part, module) in parts.iter().skip(1).zip(["x86_64", "aarch64"]) {
            let (reason, item) = part.split_once("\")]").unwrap();
            assert!(!reason.is_empty(), "{module} has no reason");
            assert!(
                item.starts_with(&format!("pub(crate)mod{module};")),
                "the exception is not on the {module} module"
            );
        }
    }

    #[test]
    fn baseline_keeps_the_simd_unsafe_code_count_at_2() {
        // Given tools/lint/baseline.txt, when the src/simd.rs entry is read, then its count is 2.
        let baseline = read("tools/lint/baseline.txt");
        let counts: Vec<&str> = baseline
            .lines()
            .filter_map(|line| line.strip_prefix("src/simd.rs "))
            .collect();
        assert_eq!(counts, ["2"]);
    }
}
