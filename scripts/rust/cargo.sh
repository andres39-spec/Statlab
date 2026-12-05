#!/bin/sh
# Runs cargo for the npm scripts (npm run engine:rust runs `cargo xtask wasm` through it). On a
# build machine (CI or WORKERS_CI set) it first installs what is missing, since Workers Builds'
# image has no Rust (see "Deployment" in CLAUDE.md): rustup with the toolchain rust-toolchain.toml
# names, and the wasm-bindgen CLI at the crate's version from its GitHub release (quicker than
# `cargo install`), checked against the SHA-256 below. It changes nothing on your own computer.
set -eu
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/../.."

# Must be the version of the wasm-bindgen crate in Cargo.lock (xtask's tests check).
WASM_BINDGEN=0.2.130
WASM_BINDGEN_SHA256=9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f

if [ -n "${CI:-}${WORKERS_CI:-}" ]; then
  if ! command -v rustup >/dev/null 2>&1; then
    echo "Installing rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path
  fi
  # With no arguments, the toolchain rust-toolchain.toml names, with its components and targets.
  rustup toolchain install
  if [ "$(wasm-bindgen --version 2>/dev/null | cut -d" " -f2)" != "$WASM_BINDGEN" ]; then
    if [ "$(uname -s)-$(uname -m)" != "Linux-x86_64" ]; then
      echo "Install wasm-bindgen-cli $WASM_BINDGEN: cargo install --locked wasm-bindgen-cli --version $WASM_BINDGEN" >&2
      exit 1
    fi
    echo "Installing wasm-bindgen-cli $WASM_BINDGEN..."
    name="wasm-bindgen-$WASM_BINDGEN-x86_64-unknown-linux-musl"
    tmp="$(mktemp -d)"
    curl --proto '=https' --tlsv1.2 -sSfL -o "$tmp/$name.tar.gz" "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$WASM_BINDGEN/$name.tar.gz"
    echo "$WASM_BINDGEN_SHA256  $tmp/$name.tar.gz" | sha256sum -c - >/dev/null
    tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
    mkdir -p "$HOME/.cargo/bin"
    install -m 755 "$tmp/$name/wasm-bindgen" "$HOME/.cargo/bin/wasm-bindgen"
    rm -rf "$tmp"
  fi
fi

exec cargo "$@"
