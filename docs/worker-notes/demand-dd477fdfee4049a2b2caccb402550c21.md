Plan: rebuild go/README.md and docs/perl.md with the task layout, one section per function.
A generator in /tmp (not committed) builds sections from docs/pages/functions.md; example outputs come from real runs.
Go: new test go/readme_examples_test.go runs every example. Perl: perl/t/22-page-examples.t (Perl cannot run here: no FFI::Platypus).
