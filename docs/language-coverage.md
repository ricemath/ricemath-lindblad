# Language coverage

Each language folder offers the functions of the C header `capi/include/ricemath_lindblad.h`.
A language can call a function with another name, or it cannot offer a function for a technical
reason. Each such case is a row in the table below, with the reason in plain words.
The tool `tools/check_language_functions.py` reads this table. Functions that a language does not
have yet are in `tools/language_gaps.txt`; that list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| go | lindblad_rhs | the name is RHS (a generic function of the `Model` type) |
| excel-xll | version | the name is not a spreadsheet function: a UDF of the add-in returns numbers, and this function returns text |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| python | *_ratio | the forms of this language come with its own task |
| python | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
