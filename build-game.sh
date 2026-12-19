#!/bin/sh
set -eu

project=$(CDPATH='' cd "$(dirname "$0")" && pwd)
tools="$project/../百日雨_Rust构建验证"
export RUSTUP_HOME="$tools/toolchain/rustup"
export CARGO_HOME="$tools/toolchain/cargo"
export CARGO_TARGET_DIR="$tools/target"
export RUSTUP_TOOLCHAIN=1.99.1
export RUSTUP_AUTO_INSTALL=0
export PATH="$tools/toolchain/bin:$CARGO_HOME/bin:$PATH"

build=$(mktemp -d "$project/.game-build.XXXXXX")
trap 'rm -rf "$build"' EXIT HUP INT TERM
cd "$project/game"
node check-cast-glossary.mjs
cargo check --frozen --target wasm32-unknown-unknown
trunk build --release --offline --frozen --public-url ./ --dist "$build/out"
test -s "$build/out/index.html"
# The archive TSV is embedded in the WASM by archives.rs.
rm -f "$build/out/assets/archives/records.tsv"
# Trunk's local build lock is not a browser resource.
rm -f "$project/public/.trunk-lock"
rsync -a --exclude=index.html --exclude=.trunk-lock "$build/out/" "$project/public/"
mv -f "$build/out/index.html" "$project/public/bairiyu.html"

for folder in assets snippets; do
    if [ -d "$build/out/$folder" ]; then
        rsync -a --delete "$build/out/$folder/" "$project/public/$folder/"
    fi
done
for file in "$project"/public/summer-web-game-*.js "$project"/public/summer-web-game-*_bg.wasm; do
    [ -f "$file" ] || continue
    [ -f "$build/out/${file##*/}" ] || rm -- "$file"
done
