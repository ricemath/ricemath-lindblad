# ricemath-lindblad for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library tells you how a small quantum system changes in time when it loses energy or
information to its surroundings. You give an energy matrix, jump matrices and rates. It gives the
state at a later time, the steady state, and numbers that describe a state.

## Install

You need R, a C compiler, GNU make and Rust. These steps are for Linux.

```sh
git clone https://github.com/ricemath/ricemath-lindblad
cd ricemath-lindblad
cargo build --release -p ricemath-lindblad-capi
R CMD INSTALL r
```

If you install from a copy of the `r` folder, set `RICEMATH_LINDBLAD_ROOT` to the full path of the
`ricemath-lindblad` folder.

## Example

A qubit starts in the upper level and decays at rate 1. The example asks for the state at time 1.

```r
library(ricemathlindblad)

h <- matrix(0, 2, 2)
rho0 <- diag(c(0, 1))
rho <- evolve_exact(h, list(destroy(2)), 1, rho0, t = 1)
print(round(Re(rho), 6))
print(round(purity_of(rho), 6))
```

Output:

```text
         [,1]     [,2]
[1,] 0.632121 0.000000
[2,] 0.000000 0.367879
[1] 0.534912
```

## Matrices and numbers

Write matrices as usual in R: `m[row, column]`. Numbers may be real or complex. If you give a plain
vector in the place of a matrix, the library reads it row by row. `d` is the number of levels. You
can leave it out when the first matrix is an R matrix. With `single = TRUE` the library computes in
single precision.

## How to read an error

Input that the library cannot use gives an R error of class `lindblad_error`. R does not stop.
The message names the function, the kind of error, the input and the reason. The error object also
has `code`, `kind`, `field`, `reason` and `index`.

```r
e <- tryCatch(destroy(0), lindblad_error = function(e) e)
e$kind   # "invalid_input"
e$field  # "d"
```

## Functions

@FUNCTIONS@
## Release notes

- 0.1.1: first R package, with every function of the C library.

## Source

[The source folder of the R package](https://github.com/ricemath/ricemath-lindblad/tree/main/r)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
