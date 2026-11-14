#!/usr/bin/env bash
# Installs the pinned Lean 4 release into the repository's git-ignored .tools
# directory. Nothing outside that directory is written: no elan, no shell
# profile, no files in the home directory.
#
# Usage: proofs/install_toolchain.sh [TOOLS_DIR]
#   TOOLS_DIR defaults to $KENOMA_TOOLS_DIR, else <main checkout>/.tools.
set -euo pipefail

VERSION="4.19.0"
ARCHIVE="lean-${VERSION}-linux.tar.zst"
URL="https://github.com/leanprover/lean4/releases/download/v${VERSION}/${ARCHIVE}"
# SHA-256 of the official release archive for Linux x86_64.
SHA256="6fe3ce97a58f44e2b3567d455b994eacec5bfe9ae7774f2a573444480ba813fe"

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=proofs/toolchain_env.sh
source "${here}/toolchain_env.sh"
tools="${1:-$(kenoma_tools_dir "${here}")}"
target="${tools}/lean"

if [[ "$(uname -s)-$(uname -m)" != "Linux-x86_64" ]]; then
    echo "error: this script installs the Linux x86_64 release; on other platforms" \
         "install Lean ${VERSION} yourself and put lake on PATH" >&2
    exit 1
fi

if [[ -x "${target}/lean-${VERSION}-linux/bin/lake" ]]; then
    echo "Lean ${VERSION} is already installed in ${target}"
    exit 0
fi

mkdir -p "${target}"
partial="$(mktemp "${target}/${ARCHIVE}.XXXXXX.part")"
trap 'rm -f "${partial}"' EXIT
echo "Downloading ${URL}"
curl --fail --location --silent --show-error --output "${partial}" "${URL}"
echo "${SHA256}  ${partial}" | sha256sum --check --quiet \
    || { echo "error: archive checksum mismatch; nothing was extracted" >&2; exit 1; }
tar --zstd -xf "${partial}" -C "${target}"
"${target}/lean-${VERSION}-linux/bin/lean" --version
echo "Installed. proofs/check.sh finds it in ${target} automatically."
