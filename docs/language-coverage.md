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
