# demand-7b9bc637 notes
Plan: resolve report.md conflict (nested markers), check tests/sverif.rs merge, rerun generator --check, add D1/D6 support-API inventory test and audit text.
Why: R2-6 DoD needs per-item evidence or graded findings, no typed oracle values.
- tests: 2 failed because my report table was counted by the inventory tests; changed to a list; next: rerun tests + gate
- 2026-12-08T23:09:26Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/npm.yml, .github/workflows/wheels.yml, .gitignore, Cargo.toml, README.md, capi/tests/mutants_17_zeros.rs, docs/mutants/4-observe-complex.md, docs/mutants/5-complex.md, docs/mutants/6-float-observe.md, docs/mutants/7-float-observe.md, docs/mutants/8-float-observe.md.
