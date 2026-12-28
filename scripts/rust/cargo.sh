#!/bin/sh
# Runs cargo for the npm scripts (npm run build runs `cargo xtask build` through it). On a
# build machine (CI or WORKERS_CI set) it first installs what is missing, since Workers Builds'
# image has no Rust (see "Deployment" in CLAUDE.md): rustup with the toolchain rust-toolchain.toml
# names, the wasm-bindgen CLI at the crate's version from its GitHub release (quicker than
# `cargo install`) and wasm-opt from binaryen's (about five times quicker than npm's, which runs
# inside Node on one core), each checked against the SHA-256 below; but for the site's build,
# Workers Builds first asks for the one GitHub Actions made. It changes nothing on your own computer.
set -eu
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/../.."

# Must be the version of the wasm-bindgen crate in Cargo.lock (xtask's tests check).
WASM_BINDGEN=0.2.130
WASM_BINDGEN_SHA256=9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f
# Must be the version of npm's binaryen in package.json (xtask's tests check).
BINARYEN=132
BINARYEN_SHA256=195ddc94f9bc89f45abdabb0b9eea86023d727ba90eac8b35b80f2544fc30572

# Workers Builds starts from nothing each time and stops a build that takes too long, so it takes
# the site GitHub Actions built from the same commit (.github/workflows/site.yml), checked against
# its SHA-256, and waits for it while that build runs. It builds the site itself when GitHub's
# build failed, or had not begun after 6 minutes.
site_from_github() {
  site="https://github.com/andres39-spec/Statlab/releases/download/site-builds/site-$WORKERS_CI_COMMIT_SHA"
  tmp="$(mktemp -d)"
  file="site-$WORKERS_CI_COMMIT_SHA.tar.gz"
  waited=0
  echo "Waiting for the site GitHub Actions builds from $WORKERS_CI_COMMIT_SHA..."
  until curl --proto '=https' -sfL -o "$tmp/$file.sha256" "$site.tar.gz.sha256"; do
    if curl --proto '=https' -sfL -o /dev/null "$site.failed"; then
      echo "GitHub's build failed."
      return 1
    fi
    if [ "$waited" -ge 360 ] && ! curl --proto '=https' -sfL -o /dev/null "$site.started"; then
      echo "GitHub's build has not begun."
      return 1
    fi
    if [ "$waited" -ge 1500 ]; then
      echo "GitHub's build is still running after 25 minutes: retry this one once its Site run is done." >&2
      exit 1
    fi
    sleep 15
    waited=$((waited + 15))
  done
  curl --proto '=https' -sSfL --retry 3 -o "$tmp/$file" "$site.tar.gz" || return 1
  (cd "$tmp" && sha256sum -c "$file.sha256") || return 1
  rm -rf dist
  tar -xzf "$tmp/$file" || return 1
  rm -rf "$tmp"
  echo "dist/ is GitHub's build of $WORKERS_CI_COMMIT_SHA."
}
if [ -n "${WORKERS_CI:-}" ] && [ -n "${WORKERS_CI_COMMIT_SHA:-}" ] && [ "$*" = "xtask build" ]; then
  if site_from_github; then exit 0; fi
  echo "Building the site here."
fi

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
  # Elsewhere the build takes npm's wasm-opt, which writes the same file, slower.
  if [ "$(uname -s)-$(uname -m)" = "Linux-x86_64" ] && [ "$(wasm-opt --version 2>/dev/null | cut -d" " -f3)" != "$BINARYEN" ]; then
    echo "Installing wasm-opt $BINARYEN..."
    name="binaryen-version_$BINARYEN-x86_64-linux.tar.gz"
    tmp="$(mktemp -d)"
    curl --proto '=https' --tlsv1.2 -sSfL -o "$tmp/$name" "https://github.com/WebAssembly/binaryen/releases/download/version_$BINARYEN/$name"
    echo "$BINARYEN_SHA256  $tmp/$name" | sha256sum -c - >/dev/null
    tar -xzf "$tmp/$name" -C "$tmp" "binaryen-version_$BINARYEN/bin/wasm-opt"
    install -m 755 "$tmp/binaryen-version_$BINARYEN/bin/wasm-opt" "$HOME/.cargo/bin/wasm-opt"
    rm -rf "$tmp"
  fi
fi

exec cargo "$@"
