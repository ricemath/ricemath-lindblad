# LINDBLAD-REFACTORY-2-LINDBLAD

Clear two tsc findings in `wasm/js/lindblad.js` (TS2345, TS7019) with behaviour unchanged.
Plan: read the JS wrapper and `tools/lint/tsconfig.lint.json`, run tsc, add JSDoc types only where the checker complains, then re-run tsc and the gate.
No arithmetic reorder, no public signature change, no fixture edit.
Checked lindblad.js alone (the sibling .d.ts hides it from `tsc -p`). TS2345 is Uint8Array<ArrayBufferLike> passed to compile; TS7019 is the untyped rest on the member wrapper.
Next: JSDoc cast of the view buffer to ArrayBuffer, and `@param {...unknown}` on that rest, then recheck.
Isolated check of lindblad.js is clean (0 diagnostics). node --check passed. Project tsc and check_lints passed. Next: tools/gate.sh.
Gate reached Go staticcheck and stopped: permission denied writing /home/kevin/.cache/staticcheck. Rust, C and JS steps before that passed. Next: rerun the gate with a writable XDG_CACHE_HOME.
Second gate, with XDG_CACHE_HOME=/tmp/lindblad-xdg-cache, ended GATE GREEN. Wasm replay: 1109 fixture rows with equal bits. Baseline untouched (lindblad.js has no expect line). Public .d.ts unchanged. No arithmetic edit.
- 2026-12-04T17:50:02Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md.
- 2026-12-04T17:51:03Z launcher: no commit for 61 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md.
- 2026-12-04T17:52:04Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md.
- 2026-12-04T17:55:36Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md, wasm/js/lindblad.js.
- 2026-12-04T17:56:37Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md, wasm/js/lindblad.js.
- 2026-12-04T17:57:38Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md, wasm/js/lindblad.js.
- 2026-12-04T17:59:10Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md, wasm/js/lindblad.js.
- 2026-12-04T18:00:12Z launcher: no commit for 60 s; 700 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md, wasm/js/lindblad.js.
- 2026-12-04T18:01:13Z launcher: no commit for 60 s; 761 s elapsed. Files changed so far: docs/worker-notes/demand-7e18d94a7e8a4f13a3dcf65f7dfe998b.md, wasm/js/lindblad.js.
