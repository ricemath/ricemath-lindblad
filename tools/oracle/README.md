# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy: the oracle environment
`ricemath-oracles` of the owner's machine has them. The gate does not run them; it checks their output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the definition of each function in mpmath at 60 digits: the commutator form, `expm` with the Taylor method, the bordered steady-state system, the closed forms, the stated discrete methods of RK4 and of the jump trajectory with exact roots), route S (an independent mpmath calculation: the Kronecker form, `expm` with the Pade method, the null eigenvector of `eig`, the Illinois root finder) and route X (numpy and scipy in float64). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs (the generator, the Taylor scaling and squaring, RK4, Dormand-Prince, the elimination, the bisection of the jump method). It sets the tolerance factor `k` of each row. It is not code under test. |
| `gen_fixtures.py` | The inputs (qubit, oscillator, two-qubit and seeded random models, states and kets, all f32 values), the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, when a `NoValue` row of the mirror differs, or when a decision of a jump trajectory is less than 1e-4 from its edge. |

Run from the repository root (about 2 minutes):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
