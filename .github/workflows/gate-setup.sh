#!/usr/bin/env bash
# Installs on the GitHub runner each tool and Rust target that tools/gate.sh requires.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cmake
# The apt cppcheck is older than the one that the gate was written for. Build a fixed version.
cppcheck_dir="$(mktemp -d)"
git clone --quiet --depth 1 --branch 2.19.0 https://github.com/danmar/cppcheck.git "$cppcheck_dir/src"
cmake -S "$cppcheck_dir/src" -B "$cppcheck_dir/build" -DCMAKE_BUILD_TYPE=Release -DUSE_MATCHCOMPILER=ON
cmake --build "$cppcheck_dir/build" --parallel "$(nproc)"
sudo cmake --install "$cppcheck_dir/build" --prefix /usr/local
cppcheck --version | grep -q '2.19.0'
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages pyright==1.1.414 ruff==0.17.6 pytest==9.0.2
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
