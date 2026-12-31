# Each language has the functions of the C header; the library exports the names of the header.
# The step runs in a shell of its own, after gate.sh has built the C library.
step "Language parity with the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_lindblad_capi.so
