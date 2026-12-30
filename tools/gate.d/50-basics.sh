# Repository basics, the parts list and the pkg-config file of the C library.
# The step runs in a shell of its own, after gate.sh has built the C library.
step "Repository basics"
python3 -I tools/parts.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-lindblad-capi "$basics_tmp/sbom.cdx.json"
test -s "$basics_tmp/sbom.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_lindblad_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_lindblad_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_lindblad_capi
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" cc -std=c99 capi/examples/example.c $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_lindblad_capi) -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > /dev/null
