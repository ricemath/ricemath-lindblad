# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C11, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, numpy and scipy as value sources for the
   oracle; no text source was read for the formulas). To add a source: check its licence, then add a row
   to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   The plan names QuTiP (BSD-3) as a reference: it was not installed and not read, and a row does not
   write QuTiP, Qiskit or SciPy integrator code from memory. numpy and scipy were called for route X
   values only.
4. Dependencies of the library: `libm` and the shared number crate (alias `num_core`), using the
   checked copy in `vendor/generated/num-core/`. No other dependency, no dev-dependency and no
   other ricemath crate (also not `ricemath-qinfo` or a ricemath ODE crate) without the owner's
   approval. The complex type, the matrix exponential and the integrators are in
   the crate. Tests may call `libm`.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and `tools/oracle/mirror.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (mpmath at 60 digits) and
   route X (numpy and scipy in float64) share no code with the crate. Route P is defined in
   the helpers of `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy
   versions, the date and the precision. The tolerance of each row is in the row; the rules are in the
   header and in the helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, numpy and scipy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/complex.rs`, `src/error.rs`, `src/types.rs`, `src/matrix.rs`,
   `src/model.rs`, `src/generator.rs`, `tests/common/`, `tools/`, `README.md`, `PLAN.md` or
   `Cargo.toml`. It may call the crate-internal helpers of those files (for example
   `crate::generator::rhs_into` and `crate::matrix::herm_at`), the public seed functions, and the
   crate-internal entries that its stub doc names from a row in its DEPENDS_ON.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Indexing is denied
   in `src/` (`clippy::indexing_slicing`): use `crate::matrix::{get, set, herm_at}` (generic over the
   entry type) and `split_at_mut` or `get_mut(..n)` for sub-slices. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std` (`powi`, `sqrt`, `abs` of a concrete float). Test files in `tests/` may use `std`.
9. A test file starts with a `//!` line and includes the helpers with `#[cfg(test)] mod common;`.

## 4. Lint rule (lint standard v1)

1. This crate follows lint standard v1 (`tools/lint/`, the `[workspace.lints.*]` tables of `Cargo.toml`,
   `.cargo/config.toml`). New code passes it, and no row weakens `tools/lint/` or the lint tables.
2. An exception is `#[expect(<lint>, reason = "...")]` on the smallest item, never `#[allow]`; each one
   adds its count to `tools/lint/baseline.txt` in the same change. The baseline only shrinks.
   `tools/lint/check_lints.py` (in the gate) checks this.
3. Tests compare floats by bits or with a bound (`common::close`, `common::within`), not with `==`
   (the lint `float_cmp`).

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`: the books of Breuer and
   Petruccione, Walls and Milburn, Gerry and Knight, Allen and Eberly, Butcher, Hairer, Norsett and
   Wanner, Golub and Van Loan, and the papers of Lindblad, Gorini, Kossakowski and Sudarshan, Dormand
   and Prince, Moler and Van Loan, Higham, Dalibard, Castin and Molmer, Dum, Zoller and Ritsch, Plenio
   and Knight were not read (they were not on the machine of the seed session).

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with the lint tables of `Cargo.toml` as errors, standard names
   and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked`. Its prerequisite check names all missing tools, modules, Rust targets and components
   with `MISSING TOOL: name` and exits 1 before any step; required checks never skip missing tools.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

8. The Perl dist `perl/` (Math::RiceMath::Lindblad) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.lindblad`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `LINDBLAD`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. The Java package `java/` uses Java 22 FFM over `capi/` with no third-party dependency. Java rows edit only `java/`, the Java gate steps, and the named user pages. Compile with `--release 22 -Xlint:all -Werror`, run plain Java main tests with native access enabled, and keep `javadoc -Xdoclint:all` warning free.
13. The C# assembly `csharp/` (`RiceMath.Lindblad`, `net10.0`) uses source-generated P/Invoke over `capi/` with no third-party package. C# rows edit only `csharp/`, the C# gate steps, and the named user pages. Warnings are errors, `dotnet format --verify-no-changes` stays clean, and `csharp/tools/generate.py --check` stays green. Do not commit `obj/` or `bin/`.

14. Every public function has an entry in `docs/bibliography/functions.toml` and a method section in `docs/methods/<module>.md`, in the same change as the function. A function that is not complete is in `docs/missing-citations.txt`; `docs/bibliography/first-gaps.txt` only gets shorter. Write "the formula is published in ...", never that a paper makes a work public domain. Run `python3 -I tools/bibliography.py --write` and keep `--check` green (the gate runs it). See `docs/bibliography/README.md`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/float.rs`, `src/complex.rs`, `src/error.rs`, `src/types.rs`, `src/matrix.rs` | The shared API: the float trait, the complex type, the error type and input checks, the limits, the entry helpers (seed; rows do not edit) |
| `src/model.rs`, `src/generator.rs` | The model type; the right side, the Liouvillian and the effective Hamiltonian with their crate-internal entries (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (mpmath, numpy, scipy), the float mirror (numpy) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration, `check_lints.py`, the baselines |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |
| `kotlin/`, `php/`, `swift/`, `vb/` | One folder for each language: its package, its tests, its page and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/` |

## C library error details

The last argument is caller-owned detail; null is allowed. Fixed functions omit it.
`Fault` holds one failure; `finish` writes detail once and returns its code.
Write outputs only after success, then write the whole detail (zero on success).
Use the core field name, or the C argument name for a null pointer.
Numeric fields and presence bits come only from fields of the core error variant.
No stored state, thread-local error or allocation is used.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (`std::process::Command`, `current_dir` is `CARGO_MANIFEST_DIR`); it never uses `include_str!` or `read_to_string` on a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
