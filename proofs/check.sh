#!/usr/bin/env bash
# Builds the Lean project from a clean state and audits every registered theorem.
#
# Fails if
#   - a Lean source contains `sorry`, `admit`, `native_decide` or declares an axiom;
#   - the project does not build;
#   - a theorem named in claims.toml does not exist;
#   - `#print axioms` reports, for any registered theorem, an axiom other than
#     propext, Classical.choice and Quot.sound;
#   - a theorem in the sources is missing from claims.toml, or a Rust test
#     named in claims.toml is in neither test file (crates/biomech and
#     crates/biomech_arm, tests/proved_properties.rs).
# Prints one summary line on success.
#
# Usage: proofs/check.sh
#   Uses the toolchain installed by proofs/install_toolchain.sh when present,
#   otherwise `lake` and `lean` from PATH.
set -euo pipefail

VERSION="4.19.0"
ALLOWED_AXIOMS=(propext Classical.choice Quot.sound)

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=proofs/toolchain_env.sh
source "${here}/toolchain_env.sh"
cd "${here}"

fail() {
    echo "proofs/check.sh: FAILED: $*" >&2
    exit 1
}

# --- toolchain ---------------------------------------------------------------
tools="$(kenoma_tools_dir "${here}")"
if [[ -x "${tools}/lean/lean-${VERSION}-linux/bin/lake" ]]; then
    export PATH="${tools}/lean/lean-${VERSION}-linux/bin:${PATH}"
    # Keep mathlib's download cache out of the home directory.
    export MATHLIB_CACHE_DIR="${MATHLIB_CACHE_DIR:-${tools}/lean/mathlib-cache}"
elif ! command -v lake >/dev/null 2>&1; then
    fail "no Lean toolchain found; run proofs/install_toolchain.sh"
fi
lean --version | grep -q "version ${VERSION}" \
    || fail "Lean ${VERSION} is required, found: $(lean --version)"

# --- sources -----------------------------------------------------------------
sources=(Kenoma.lean Kenoma/*.lean)
if grep -nwE 'sorry|admit|native_decide' "${sources[@]}"; then
    fail "a source contains sorry, admit or native_decide (listed above)"
fi
if grep -nE '^[[:space:]]*(private[[:space:]]+|protected[[:space:]]+)?axiom[[:space:]]' "${sources[@]}"; then
    fail "a source declares an axiom (listed above)"
fi

# --- registry ----------------------------------------------------------------
claims="$(grep -c '^\[\[claim\]\]' claims.toml || true)"
mapfile -t names < <(sed -n 's/^lean = "\(.*\)"$/\1/p' claims.toml)
mapfile -t tests < <(sed -n 's/^rust_test = "\(.*\)"$/\1/p' claims.toml)
[[ "${claims}" -gt 0 ]] || fail "claims.toml registers no theorem"
[[ "${#names[@]}" -eq "${claims}" && "${#tests[@]}" -eq "${claims}" ]] \
    || fail "claims.toml: every [[claim]] needs exactly one lean and one rust_test line"
duplicates="$(printf '%s\n' "${names[@]}" | sort | uniq -d)"
[[ -z "${duplicates}" ]] || fail "claims.toml registers a theorem twice: ${duplicates}"
duplicates="$(printf '%s\n' "${tests[@]}" | sort | uniq -d)"
[[ -z "${duplicates}" ]] || fail "claims.toml uses a Rust test twice: ${duplicates}"

# Every theorem in the sources is registered (lemmas are unregistered helpers).
for file in Kenoma/*.lean; do
    module="$(basename "${file}" .lean)"
    while read -r theorem; do
        # grep reads the whole list (no -q): stopping at the first match
        # can kill printf with SIGPIPE, which pipefail reports as a failure.
        printf '%s\n' "${names[@]}" | grep -xF "Kenoma.${module}.${theorem}" >/dev/null \
            || fail "theorem Kenoma.${module}.${theorem} is not registered in claims.toml"
    done < <(sed -n 's/^theorem \([^ ]*\).*/\1/p' "${file}")
done

# Every registered Rust test exists. The laws of `biomech` are tested in its
# own crate; the arm model's laws (the grip, the strength studies, binding
# tissue) in `biomech_arm`, which `biomech` cannot depend on.
tests_files=(
    "${here}/../crates/biomech/tests/proved_properties.rs"
    "${here}/../crates/biomech_arm/tests/proved_properties.rs"
)
for tests_file in "${tests_files[@]}"; do
    [[ -f "${tests_file}" ]] || fail "missing ${tests_file}"
done
for test in "${tests[@]}"; do
    grep -qE "^fn ${test}\(" "${tests_files[@]}" \
        || fail "Rust test ${test} is in neither crates/biomech nor crates/biomech_arm tests/proved_properties.rs"
done

# --- clean build ---------------------------------------------------------------
# Only this project's own build products are removed. Mathlib is not rebuilt:
# its prebuilt objects for the pinned commit are downloaded once.
rm -rf .lake/build
if [[ ! -d .lake/packages/mathlib/.lake/build/lib ]]; then
    # The download sometimes returns a short error page instead of the archive
    # (seen in CI when two runs start together). A bad leantar archive would be
    # reused on the next attempt, so it is removed before retrying. The objects
    # fetched are the same pinned ones either way.
    fetched=0
    for attempt in 1 2 3 4; do
        if lake exe cache get; then
            fetched=1
            break
        fi
        echo "proofs/check.sh: mathlib cache fetch failed (attempt ${attempt}); retrying" >&2
        if [[ -n "${MATHLIB_CACHE_DIR:-}" ]]; then
            rm -f "${MATHLIB_CACHE_DIR}"/leantar-*.tar.gz
        fi
        sleep $((attempt * 20))
    done
    [[ "${fetched}" -eq 1 ]] || fail "could not fetch the prebuilt mathlib objects"
fi
lake build Kenoma || fail "the Lean project does not build"

# --- axiom audit ---------------------------------------------------------------
audit=".lake/build/AxiomAudit.lean"
{
    echo "import Kenoma"
    for name in "${names[@]}"; do
        echo "#print axioms ${name}"
    done
} > "${audit}"
if ! report="$(lake env lean "${audit}" 2>&1)"; then
    echo "${report}" >&2
    fail "a registered theorem does not exist (see the errors above)"
fi
# One line of text, so a wrapped axiom list cannot hide an entry.
flat="$(printf '%s' "${report}" | tr '\n' ' ' | tr -s ' ')"
for name in "${names[@]}"; do
    if [[ "${flat}" == *"'${name}' does not depend on any axioms"* ]]; then
        continue
    fi
    marker="'${name}' depends on axioms: ["
    [[ "${flat}" == *"${marker}"* ]] || fail "no axiom report for ${name}"
    list="${flat#*"${marker}"}"
    list="${list%%]*}"
    IFS=', ' read -r -a used <<< "${list}"
    for axiom in "${used[@]}"; do
        allowed=false
        for candidate in "${ALLOWED_AXIOMS[@]}"; do
            [[ "${axiom}" == "${candidate}" ]] && allowed=true
        done
        "${allowed}" || fail "${name} depends on the axiom ${axiom}"
    done
done

echo "proofs/check.sh: OK: ${#names[@]} theorems checked (clean build; no sorry, admit or" \
    "added axiom; only propext, Classical.choice and Quot.sound used; ${#tests[@]} Rust tests registered)"
