# LINDBLAD-REFACTORY-2-LINDBLAD

Clear two tsc findings in `wasm/js/lindblad.js` (TS2345, TS7019) with behaviour unchanged.
Plan: read the JS wrapper and `tools/lint/tsconfig.lint.json`, run tsc, add JSDoc types only where the checker complains, then re-run tsc and the gate.
No arithmetic reorder, no public signature change, no fixture edit.
