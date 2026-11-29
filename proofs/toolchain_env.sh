# Shared by install_toolchain.sh and check.sh: where the local toolchain lives.
# Source this file; it defines functions and changes nothing.

# Prints the directory that holds local tool installs. The repository ignores
# `.tools/` at its root; a linked git worktree shares the main checkout's copy.
kenoma_tools_dir() {
    local here="$1"
    if [[ -n "${KENOMA_TOOLS_DIR:-}" ]]; then
        printf '%s\n' "${KENOMA_TOOLS_DIR}"
        return
    fi
    local common
    if common="$(git -C "${here}" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
        printf '%s\n' "$(dirname "${common}")/.tools"
    else
        printf '%s\n' "$(dirname "${here}")/.tools"
    fi
}
