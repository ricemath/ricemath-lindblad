#!/usr/bin/env bash
# Visual Basic package gate: build with no package source, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Visual Basic: $tool is not installed" >&2; exit 1; }
done

cargo build --release --offline --locked -p ricemath-lindblad-capi
LIB="$PWD/target/release/libricemath_lindblad_capi.so"
OUT=target/vb
mkdir -p "$OUT"
rm -rf "$OUT/nosrc" "$OUT/page"
mkdir -p "$OUT/nosrc" "$OUT/page"
cargo run --offline --locked --quiet -p ricemath-lindblad-wasm --example fixture_results > "$OUT/fixture_results.tsv"

# The example of the page: code block, then output block.
python3 -I - "$OUT/page" <<'PYEOF'
import re
import sys
from pathlib import Path

dest = Path(sys.argv[1])
text = Path("vb/README.md").read_text()
code = re.findall(r"```vb\n(.*?)```", text, re.DOTALL)
outs = re.findall(r"```text\n(.*?)```", text, re.DOTALL)
if len(code) != 1 or len(outs) < 1:
    sys.exit("vb/README.md must have one vb block and a text block after it")
(dest / "Program.vb").write_text(code[0])
(dest / "expected.txt").write_text(outs[0])
PYEOF
cat > "$OUT/page/Page.vbproj" <<'XML'
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>Page</AssemblyName>
    <TargetFramework>net10.0</TargetFramework>
    <OptionStrict>On</OptionStrict>
    <OptionExplicit>On</OptionExplicit>
    <OptionInfer>On</OptionInfer>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
    <OutputPath>../../bin/Page/Release/net10.0/</OutputPath>
    <AppendTargetFrameworkToOutputPath>false</AppendTargetFrameworkToOutputPath>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="Program.vb" />
    <ProjectReference Include="../../../csharp/src/RiceMath.Lindblad.csproj" />
  </ItemGroup>
</Project>
XML

NOSRC="$PWD/$OUT/nosrc"
for project in vb/tests/RiceMath.Lindblad.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$project" -c Release -warnaserror -nologo -v q -p:RestoreSources="$NOSRC"
done
dotnet build "$OUT/page/Page.vbproj" -c Release -warnaserror -nologo -v q -p:RestoreSources="$NOSRC"

export RICEMATH_LINDBLAD_LIB="$LIB"
dotnet "$OUT/bin/RiceMath.Lindblad.Vb.Tests/Release/net10.0/RiceMath.Lindblad.Vb.Tests.dll" "$OUT/fixture_results.tsv"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example.txt"
dotnet "$OUT/bin/Page/Release/net10.0/Page.dll" > "$OUT/page/actual.txt"
diff "$OUT/page/expected.txt" "$OUT/page/actual.txt" || { echo "Visual Basic: page example differs" >&2; exit 1; }
diff "$OUT/page/expected.txt" "$OUT/example.txt" || { echo "Visual Basic: Example project differs from the page" >&2; exit 1; }
echo "Visual Basic package: tests and page example passed"
