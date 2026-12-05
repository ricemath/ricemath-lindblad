Inspect the listed zeros survivor and text timeout within the assigned checkout.
Add only meaningful regression coverage; document equivalent mutations with code facts.
Use the available mutation runner or the authorized manual fallback, then run the project gate.
Keep production code, fixtures, dependencies, and the task plan unchanged.
Initial mutation run needed its output directory created; rerun now tests 54 mutants. Index lacks Rust sources, so inspected the named source directly.
Confirmed zeros is equivalent for both sealed float types; text division by one has no progress or loop limit. Existing private tests already cover both facts; adding exported zero-jump boundary checks.
Added two C caller tests for empty jump models, exact/extended output lengths, null outputs, bitwise core results, and complete error detail. Documented the equivalent zeros mutant and unbounded text mutant; focused tests are compiling.
Focused tests pass: two tests in 0.00 seconds. Fixed formatting and made empty input buffers disjoint; focused Clippy and the full gate are running. Initial mutation sweep reproduced the text timeout.
Clippy caught a safety comment separated from its unsafe block by rustfmt inside a macro. Shortened the expression so the comment stays adjacent; rerunning the gate.
Initial sweep finished: 54 mutants, 35 caught, 17 unviable, one equivalent zeros survivor, and one text timeout (exit 3). Gate now passes Clippy and lint standard; starting the final mutation sweep.
Final sweep running with two build jobs per worker. Scope review confirms only the new C test, mutation report and required worker notes changed; production source is untouched.
Workspace tests passed in the gate, including C and WebAssembly packages; no_std checks are next. Final mutation sweep baseline passed with new tests; waiting for its exception summary.
Final sweep reproduced the UTF-8 text timeout at line 79. No production change is needed or allowed; the report identifies the non-advancing mutated cursor.
- 2026-12-05T03:53:35Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: capi/tests/mutants_6_zeros.rs, docs/mutants/capi-6-zeros.md, docs/worker-notes/demand-a4be19c705fd48b283d05cee61d7da74.md.
Gate passed workspace/no_std tests, rustdoc, validation report and microcontroller build; Go checks are running. Final mutation sweep still running after its expected text timeout.
Final sweep completed with the same 54-mutant counts (35 caught, 17 unviable, one equivalent survivor, one timeout). Gate hit read-only Staticcheck cache; rerunning unchanged gate with caches under target/check-cache.
Gate rerun uses writable XDG and golangci-lint caches; no code or gate configuration was changed for the cache failure. Waiting for the remaining checks.
Writable cache resolved the gate blocker. Go lint and race tests passed; cross builds and C/WebAssembly/Python/Perl checks continue.
Finished: final gate exited 0 with last line GATE GREEN; included 855 C checks, 1109 WebAssembly rows, 1180 Python tests and 445 Perl checks. Both mutation sweeps and scope review complete; only new test/report and required worker notes changed, with no production changes.
