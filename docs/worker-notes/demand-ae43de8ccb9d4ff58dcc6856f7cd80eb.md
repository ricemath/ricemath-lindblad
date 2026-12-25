# Worker Notes: LINDBLAD-TESTS-PASS-WITHOUT-OTHER-PROGRAMS

Goal: Ensure `cargo test --workspace --no-fail-fast` passes with only Rust tools (no cc, c++, python3, bash, etc.) when `RICEMATH_REPO_TESTS` is unset, while `tools/gate.sh` exports `RICEMATH_REPO_TESTS=1` and fails if any required program is missing.
Plan:
1. Search `tests/` and `capi/tests/` for all `Command::new(` calls and check `tools/gate.sh`.
2. Add `tests/tool_present/mod.rs` (and in `capi/tests/` if needed).
3. Update all tests that invoke external programs to use `tool_present` and add `#[cfg(unix)]` / `not(target_env = "musl")` where appropriate.
4. Verify with both `RICEMATH_REPO_TESTS` unset (minimal PATH) and `tools/gate.sh`.
- 2026-12-25T16:47:51Z launcher: no commit for 60 s; 163 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:48:53Z launcher: no commit for 60 s; 225 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:49:54Z launcher: no commit for 60 s; 287 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:50:56Z launcher: no commit for 60 s; 349 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:51:59Z launcher: no commit for 61 s; 412 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:53:01Z launcher: no commit for 60 s; 474 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:54:03Z launcher: no commit for 60 s; 535 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:55:03Z launcher: no commit for 60 s; 596 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:56:05Z launcher: no commit for 61 s; 657 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:57:06Z launcher: no commit for 60 s; 719 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:58:07Z launcher: no commit for 60 s; 779 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T16:59:12Z launcher: no commit for 61 s; 844 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:00:13Z launcher: no commit for 60 s; 905 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:01:18Z launcher: no commit for 61 s; 970 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:02:19Z launcher: no commit for 60 s; 1032 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:03:23Z launcher: no commit for 60 s; 1095 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:04:24Z launcher: no commit for 60 s; 1156 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:05:26Z launcher: no commit for 60 s; 1218 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:06:29Z launcher: no commit for 60 s; 1282 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:07:31Z launcher: no commit for 60 s; 1343 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:08:45Z launcher: no commit for 73 s; 1418 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:09:46Z launcher: no commit for 60 s; 1478 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:10:48Z launcher: no commit for 60 s; 1541 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
- 2026-12-25T17:11:54Z launcher: no commit for 62 s; 1606 s elapsed. Files changed so far: docs/worker-notes/demand-ae43de8ccb9d4ff58dcc6856f7cd80eb.md, tests/docs_reference.rs, tests/docs_rustdoc.rs, tests/tool_present/mod.rs.
