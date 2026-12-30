#!/bin/sh
# Makes out/Chuck-and-Holly-Setup-<version>.exe. In Git Bash, with Rust, Python and NSIS. It publishes nothing.
set -e
cd "$(dirname "$0")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MSYS2_ARG_CONV_EXCL='-D'
NSIS=${MAKENSIS:-$LOCALAPPDATA/ChuckholeBuild/nsis-3.11/makensis.exe}
python licences.py
# Without the second part, the name of whoever builds it would be in the program, in the paths of the libraries.
HOME_OF_CARGO=$(cygpath -w "${CARGO_HOME:-$HOME/.cargo}")
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$HOME_OF_CARGO=cargo" cargo build --locked --release --target x86_64-pc-windows-msvc
mkdir -p out
"$NSIS" -V2 -INPUTCHARSET UTF8 -DVERSION="$V" -DBIN="$(cygpath -w "${CARGO_TARGET_DIR:-target}/x86_64-pc-windows-msvc/release")" -DOUT="$(cygpath -w "$PWD/out/Chuck-and-Holly-Setup-$V.exe")" installer.nsi
ls -la out
