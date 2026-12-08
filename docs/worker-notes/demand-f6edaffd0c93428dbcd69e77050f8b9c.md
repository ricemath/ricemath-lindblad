# Worker notes: LINDBLAD-README-FOR-RUST-USERS

Plan: rewrite README.md for Rust users on crates.io (intro, Install, Example, guides, tables,
Other languages, Citations and licence). Remove factory-progress and publish-state text.
Add tests/readme_for_users.rs that checks the order of headings and the forbidden strings.
Keep the README example in sync with tests/doc_examples.rs. Then run tools/gate.sh.

- Read README.md, AGENTS.md; next: read doc_examples.rs and the language docs status sections.
