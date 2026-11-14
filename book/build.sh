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

cargo build --locked -p biomech_wasm --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir book/src/labs/pkg target/wasm32-unknown-unknown/release/biomech_wasm.wasm
mkdir -p book/src/labs/vendor
cp browser/simple-graph/vendor/three.module.js browser/simple-graph/vendor/three.core.js browser/simple-graph/vendor/LICENSE book/src/labs/vendor/
python3 tools/book/sources.py render
python3 tools/book/sources.py check
mdbook build book
echo "Book written to target/book"
