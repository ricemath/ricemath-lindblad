# PHP Lindblad library

**Languages:** [Rust](https://github.com/ricemath/ricemath-lindblad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-lindblad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-lindblad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-lindblad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-lindblad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-lindblad/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-lindblad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-lindblad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-lindblad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-lindblad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-lindblad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-lindblad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-lindblad/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-lindblad/blob/main/cobol/README.md)

This library follows a small quantum system that exchanges energy with its surroundings.
It advances a density matrix, finds a steady state, and simulates one quantum jump.
It uses dense matrices with at most 16 levels. The matrix exponential accepts at most 256 rows.
Every formula uses hbar = 1. Choose one time unit. A rate and an angular frequency use the inverse of that unit.

A complex array stores the real part, then the imaginary part, and then the next entry.
Matrices use row order. A matrix of `d` by `d` complex entries has `2*d*d` array elements.
The package calls the C library through FFI. It keeps no native state after a call returns.

## Install

You need PHP 8.2 or later and the FFI extension.
Copy the `php/` folder from a checkout of this repository.
Build the C library:

```sh
cargo build --release --offline --locked -p ricemath-lindblad-capi
```

On Linux the library file is `target/release/libricemath_lindblad_capi.so`.
On macOS it is `libricemath_lindblad_capi.dylib`. On Windows it is `ricemath_lindblad_capi.dll`.
Point `RICEMATH_LINDBLAD_LIB` at that file.

Use a Composer path repository in your own project. Put this in your `composer.json`:

```json
{
  "repositories": [
    {
      "type": "path",
      "url": "../ricemath-lindblad/php"
    }
  ],
  "require": {
    "php": ">=8.2",
    "ext-ffi": "*",
    "ricemath/lindblad": "*"
  }
}
```

Run `composer update` in your project.
The package is not on Packagist.

The loader checks three places, in this order.
It loads the file named by `RICEMATH_LINDBLAD_LIB` when that variable is set.
It then looks in `php/lib/` for the shared library.
It then uses the system library search.
When every place fails, the exception lists each place that it tried.

## Web server

A command-line script can enable FFI for one run:

```sh
php -d ffi.enable=1 example.php
```

Set `ffi.enable=1` in `php.ini` when every script may use FFI.

A web server should not set `ffi.enable=1` for all requests.
Set `ffi.enable=preload`.
Set `opcache.preload` to a preload script that loads this package.
Only the preload script can then call FFI.
Give `RICEMATH_LINDBLAD_LIB` to the worker before the worker starts.
The worker keeps the loaded library.

## Example

Save this program as `example.php` in the repository root.
It loads the package from the checkout. After Composer installs the package, use `require 'vendor/autoload.php';` in place of the bootstrap line.
The program lets an excited qubit decay for one time unit at rate one.

```php
<?php

declare(strict_types=1);

require 'php/src/bootstrap.php';

use RiceMath\Lindblad\Lindblad;

setlocale(LC_NUMERIC, 'C');
$rho = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
$relaxed = Lindblad::qubitRelaxation(1.0, 0.0, 0.0, $rho, 1.0);
printf("excited population: %.6f\n", $relaxed->out[6]);
$purity = Lindblad::purityOf(2, $relaxed->out);
printf("purity: %.6f\n", $purity->real);
```

```text
excited population: 0.367879
purity: 0.534912
```

## Errors

A failed call throws `RiceMath\Lindblad\LindbladException`.
`kind` is an enum. The cases are `Ok`, `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, and `UnknownError`.
`label()` returns the C name, such as `INVALID_INPUT`.
`detail` is a readonly object. It holds every field of the C error detail:
`code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field`, and `reason`.
The `set` bits 1, 2, 4, 8, and 16 mark which numeric fields are present, in that order.
`code` keeps the native status. The low byte is the kind. The upper bits name the argument position.

```php
<?php

declare(strict_types=1);

require 'php/src/bootstrap.php';

use RiceMath\Lindblad\Lindblad;
use RiceMath\Lindblad\LindbladException;

try {
    Lindblad::destroy(0);
} catch (LindbladException $error) {
    echo $error->kind->label() . ': ' . $error->detail->field . ': ' . $error->detail->reason . "\n";
}
```

```text
INVALID_INPUT: d: is outside its range
```

## Read a result

A method returns a readonly `Result`.
Read `out` for an array. A complex array stores the real part, then the imaginary part.
Read `real` for one real number.
Read `complex` for one complex number. `complex->re` is the real part. `complex->im` is the imaginary part.
Read `values` and `vectors` for the eigenvalues and eigenvectors of a Hermitian matrix.
Read `count` for a whole-number count, such as an accepted step count or a jump count.
This library does not return a standard deviation with a result. A result has no uncertainty note.

The float form of a method ends in `F32`. It uses the same inputs and the same result unit.
Pass PHP floats. The wrapper narrows them to 32-bit values at the C boundary.

## Functions

<!-- php-functions:start -->
<!-- php-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-lindblad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
