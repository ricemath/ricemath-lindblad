# Assistant descriptions: an entry and a true example for each function, and a word search that finds them.
# The step runs in a shell of its own, after gate.sh has built the C library.
step "Assistant descriptions and search words"
export PYTHONPATH=python RICEMATH_LINDBLAD_LIB="$PWD/target/release/libricemath_lindblad_capi.so"
python3 tools/check_assistant.py pyrmathlindblad --self-test
python3 tools/check_assistant.py pyrmathlindblad
