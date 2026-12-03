Implement the JavaScript wrapper and declarations from the existing WebAssembly ABI.
Read the plan and binding contracts first; use module metadata for function numbers.
Verify values, errors and declaration parity with Node, then run the repository gate.
Keep the task plan and protected core files unchanged.
- 2026-12-03T14:51:24Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-a8dfa03f69c74093a6a28f25bc186adb.md.
Confirmed 41 existing ABI functions and recorded the expected missing-wrapper failure; implementing one metadata table for packing and named members.
Wrote wrapper, package metadata and declarations; checking strict JavaScript types and building wasm32 before value/error checks.
Strict JavaScript type checks passed and release wasm32 build succeeded; running the documented Node criteria and the complete gate.
Documented Node checks passed (trace { re: 1, im: 0 }); extending validation to every named member and malformed calls while the gate runs.
All f64 calls passed; f32 rejected the test tolerance 1e-6 as below its core minimum. Updated test input to 0.001 and added persistent all-member checks to the documentation.
All 41 named members now agree with raw ABI calls in both precisions; documented checks also pass for errors, declaration parity, all source forms and memory growth.
Confirmed full positioned C error status and unknown-name rejection preserving module results; strict type checking passes. Gate passed lint steps and is compiling workspace tests.
Additional Node checks passed for DataView input, actual memory growth inside args(), recovery after a malformed large call, and the no_value error. Workspace tests passed; no_std tests are running.
Gate passed workspace/no_std tests, report comparison, rustdoc and the microcontroller build; Go checks are in progress. Documented tests also cover growth during args() and no_value.
Gate stopped at staticcheck because its default cache directory is read-only; rerunning unchanged gate with XDG_CACHE_HOME pointing to a writable temporary cache.
Retry again passed Rust checks and reached Go static analysis using the writable cache; wrapper source and documented Node checks are complete.
- 2026-12-03T14:58:32Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-a8dfa03f69c74093a6a28f25bc186adb.md, wasm/js/lindblad.d.ts, wasm/js/lindblad.js, wasm/js/package.json.
Go static analysis passed with zero issues; waiting for race tests and the remaining gate steps. No additional implementation changes are needed.
Final: release wasm32 build and strict type checks passed. Node output: all 41 members in both precisions: OK; trace { re: 1, im: 0 }; wrapper values, errors, declarations, source forms and memory growth: OK. Gate with XDG_CACHE_HOME=/tmp/lindblad-wasm3-cache exited 0, C smoke reported 855 checks, and last line was GATE GREEN. Ready for launcher snapshot; no git writes performed.
