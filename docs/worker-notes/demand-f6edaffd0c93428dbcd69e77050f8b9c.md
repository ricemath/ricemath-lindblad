# Worker notes: LINDBLAD-README-FOR-RUST-USERS

Plan: rewrite README.md for Rust users on crates.io (intro, Install, Example, guides, tables,
Other languages, Citations and licence). Remove factory-progress and publish-state text.
Add tests/readme_for_users.rs that checks the order of headings and the forbidden strings.
Keep the README example in sync with tests/doc_examples.rs. Then run tools/gate.sh.

- Read README.md, AGENTS.md; next: read doc_examples.rs and the language docs status sections.
- README had no factory-progress block; removed the publish-state lines and the path install line.
- Statuses from docs Status sections: all "complete, not yet published" except Perl (no docs/perl.md, part tests only): partial.
- tests/doc_examples.rs had a fixed list of README `##` headings; updated that list (necessary, else the test fails).
- Wrote tests/readme_for_users.rs. Replaced panic! with assert! for lint safety.
- Last: cargo test and tools/gate.sh calls were refused by the permission layer; tests NOT run here. Checked forbidden strings by git grep: none.
- A stray placeholder file was written by mistake one level above the work tree (../tests/readme_for_users.rs); rm is forbidden, so it is left for the launcher to clean.
- docs/worker-notes/commit-msg.txt is an unneeded commit-message file (launcher commits snapshots itself).
