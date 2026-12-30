# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X values: `scipy.linalg.expm`, `scipy.optimize.brentq` |
| Breuer, H.-P. and Petruccione, F., The Theory of Open Quantum Systems | as published | book (cite) | text | the master equation, the Liouvillian, the jump method; not read for the seed (`read: none`) |
| Lindblad (1976); Gorini, Kossakowski and Sudarshan (1976) | as published | papers (cite) | text | the form of the generator; not read for the seed (`read: none`) |
| Dalibard, Castin and Molmer (1992); Dum, Zoller and Ritsch (1992); Plenio and Knight (1998) | as published | papers (cite) | text | the quantum jump method; not read for the seed (`read: none`) |
| Dormand and Prince (1980); Hairer, Norsett and Wanner; Butcher | as published | paper and books (cite) | text | the Runge-Kutta methods; not read for the seed (`read: none`) |
| Moler and Van Loan (2003); Higham (2005); Golub and Van Loan | as published | papers and book (cite) | text | the matrix exponential, elimination; not read for the seed (`read: none`) |
| Walls and Milburn; Gerry and Knight; Allen and Eberly; Nielsen and Chuang | as published | books (cite) | text | oscillator states, the optical Bloch equations, expectation values; not read for the seed (`read: none`) |
| QuTiP | not installed | BSD-3-Clause | documentation | named by the plan as a reference; not installed, not read, not called |
<!-- parts -->

The Rust code is written new from the mathematical definitions. The method details (the order of the
sums, the Taylor degree and the scaling rule of the exponential, the step-size rule of the adaptive
method, the pivot rule and the tiny-pivot test of the steady state, the bisection and its stop rule for
the jump times, the scaling by a power of two of the ket norms and of the driven qubit) were written in
the seed session and checked against the oracle and the float mirror.

The packages mpmath, numpy and scipy were called for values in the oracle environment
(`ricemath-oracles`). Their source was not read to write the Rust code, the oracle or the mirror. The
Dormand-Prince tableau constants in the stub doc and the mirror are the published coefficients of the
method, written from the definition of the pair.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, LAPACK
translations under GPL and any other GPL or LGPL code. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, of QuTiP, of Qiskit or of an ODE library while writing this repository. Nothing
was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

Owner decision of 2026-12-25 (see `AGENTS.md`, section 1): only public academic papers, government publications and open source works with a licence that fits MIT OR Apache-2.0 may be read; no paid standard. The register of works, their publication data and their read state is `docs/bibliography/works.toml`; the gap list is `docs/missing-citations.txt`. No function of part 1 names a paid standard as its only source.
