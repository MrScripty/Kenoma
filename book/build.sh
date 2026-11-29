#!/usr/bin/env bash
# Builds the book into target/book: compiles the laboratories to WebAssembly,
# generates their JavaScript glue, then renders the Markdown with mdBook.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -d .tools/cargo/bin ]]; then PATH="$PWD/.tools/cargo/bin:$PATH"; fi

# The glue generator must match the wasm-bindgen crate version exactly.
version=$(python3 -c 'import tomllib; print(next(p["version"] for p in tomllib.load(open("Cargo.lock","rb"))["package"] if p["name"]=="wasm-bindgen"))')
if [[ "$(wasm-bindgen --version)" != "wasm-bindgen $version" ]]; then
  echo "Install the matching glue generator: cargo install wasm-bindgen-cli --version $version --locked" >&2
  exit 1
fi
for tool in mdbook mdbook-katex; do
  command -v "$tool" >/dev/null || { echo "Missing $tool: cargo install --locked $tool" >&2; exit 1; }
done

# Panic messages in the WebAssembly carry source paths. Map the checkout, the
# cargo home and the home directory to fixed names, so that a local build
# carries no user's paths (rustc applies the last matching prefix). The flags
# are passed unit-separated (CARGO_ENCODED_RUSTFLAGS) because a path may hold
# spaces. They change no code, only the recorded paths.
remap=("--remap-path-prefix=$HOME=/home")
remap+=("--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo")
remap+=("--remap-path-prefix=$PWD=/kenoma")
encoded="$(printf '%s\x1f' "${remap[@]}")"
encoded="${encoded%$'\x1f'}"
if [[ -n "${CARGO_ENCODED_RUSTFLAGS:-}" ]]; then encoded="$CARGO_ENCODED_RUSTFLAGS"$'\x1f'"$encoded"; fi
CARGO_ENCODED_RUSTFLAGS="$encoded" \
  cargo build --locked -p biomech_wasm --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir book/src/labs/pkg "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/biomech_wasm.wasm"
# The licence notices of the Rust crates compiled into the WebAssembly travel with it.
python3 tools/book/wasm_notices.py book/src/labs/pkg/THIRD-PARTY-NOTICES.txt
mkdir -p book/src/labs/vendor
cp browser/simple-graph/vendor/three.module.js browser/simple-graph/vendor/three.core.js browser/simple-graph/vendor/LICENSE book/src/labs/vendor/
python3 tools/book/sources.py render
python3 tools/book/sources.py check
mdbook build book
echo "Book written to target/book"
