#!/usr/bin/env bash
# Removes the paths in tools/publish/rewrite-paths.txt from every commit of one
# branch that is not already in a base commit (the published main), then proves
# the result. Built-in git only (filter-branch --index-filter with
# `git rm --cached --ignore-unmatch`); git-filter-repo is not needed.
#
#   tools/publish/rewrite.sh --repo DIR --branch NAME --base COMMIT [--paths FILE] [--sign]
#
#   --repo    the repository to rewrite. Use a fresh clone made for the purpose
#             (`git clone --no-local --bare <main checkout> DIR`), never the main
#             checkout: its worktrees and other branches keep the old history.
#   --branch  the branch to rewrite (refs/heads/NAME), e.g. feature/accurate-arm-baseline
#   --base    the published commit the branch builds on (GitHub's main). Commits
#             reachable from it are never touched.
#   --paths   the list of exact paths (default: the list beside this script,
#             read before the repository is touched).
#   --sign    re-sign every rewritten commit with the configured signing key
#             (`git commit-tree -S`); filter-branch otherwise drops signatures.
#
# What it checks afterwards (and exits 1 if any fails):
#   1. the base is still an ancestor and the branch has as many commits after it
#      as before, with the same authors, committers, dates and messages;
#   2. pairing the old and new commits in the same topological order, each new
#      commit's tree differs from its original only by the listed paths;
#   3. no listed path occurs in any commit after the base;
#   4. no blob that was ever stored at a listed path after the base is reachable
#      from the rewritten branch, under any name, unless the base itself already
#      publishes the same bytes (listed as a note);
#   5. the final tree equals the original apart from deletions of listed paths.
# The original tip is kept as refs/kenoma-rewrite-original/heads/NAME; to undo:
#   git update-ref refs/heads/NAME refs/kenoma-rewrite-original/heads/NAME
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="" branch="" base="" paths="${here}/rewrite-paths.txt" sign=""
while [[ $# -gt 0 ]]; do
    case "$1" in
        --repo) repo="$2"; shift 2 ;;
        --branch) branch="$2"; shift 2 ;;
        --base) base="$2"; shift 2 ;;
        --paths) paths="$2"; shift 2 ;;
        --sign) sign=1; shift ;;
        *) echo "rewrite.sh: unknown argument $1" >&2; exit 2 ;;
    esac
done
[[ -n "$repo" && -n "$branch" && -n "$base" ]] || { sed -n '2,20p' "$0" >&2; exit 2; }
fail() { echo "rewrite.sh: FAILED: $*" >&2; exit 1; }

work="$(mktemp -d "${TMPDIR:-/tmp}/kenoma-rewrite.XXXXXX")"
trap 'rm -rf "$work"' EXIT
grep -v -e '^#' -e '^[[:space:]]*$' "$paths" | LC_ALL=C sort -u > "$work/paths"
count_paths=$(wc -l < "$work/paths")
[[ "$count_paths" -gt 0 ]] || fail "no paths in $paths"

cd "$repo"
export GIT_LITERAL_PATHSPECS=1 LC_ALL=C
if [[ "$(git rev-parse --is-bare-repository)" != true ]]; then
    [[ -z "$(git status --porcelain --untracked-files=no)" ]] || fail "the working tree of $repo has changes"
fi
old=$(git rev-parse --verify "refs/heads/${branch}^{commit}") || fail "no branch $branch"
base=$(git rev-parse --verify "${base}^{commit}") || fail "no commit $base"
git merge-base --is-ancestor "$base" "$old" || fail "$base is not an ancestor of $branch"
git ls-tree -r --name-only "$base" | sort > "$work/base-tree"
[[ -z "$(comm -12 "$work/base-tree" "$work/paths")" ]] \
    || fail "a listed path is in the base commit; it is already published and cannot be rewritten here"

echo "rewrite.sh: $branch at $old, base $base, $count_paths paths"
commits=$(git rev-list --count "$base..$old")
# A commit made on GitHub (a pull request's merge) after the base means the base
# is older than the published main: rewriting would change published commits
# and the branch would no longer descend from main.
on_github=$(git log --format='%H %ce' "$old" "^$base" | awk '$2 == "noreply@github.com" { print $1 }')
[[ -z "$on_github" ]] || fail "commit(s) made on GitHub after the base ($(head -3 <<< "$on_github" | tr '\n' ' ')): is --base GitHub's current main?"
meta() { git log --topo-order --format='%H%x00%an%x00%ae%x00%ad%x00%cn%x00%ce%x00%cd%x00%B%x01' "$1" "^$base" | cut -d $'\x00' -f 2- ; }
meta "$old" | sha256sum > "$work/meta-old"
git rev-list --topo-order --reverse "$old" "^$base" > "$work/commits-old"

# Every blob ever stored at a listed path after the base (each version enters
# through some commit's change against one of its parents).
git log -m --raw --no-abbrev --no-renames --format= "$old" "^$base" \
    | awk -F'\t' 'NR==FNR { want[$0]=1; next } ($2 in want) { split($1, f, " "); if (f[4] !~ /^0+$/) print f[4] }' \
        "$work/paths" - | sort -u > "$work/blobs"
echo "rewrite.sh: $commits commits after the base; $(wc -l < "$work/blobs") blob versions stored at listed paths"

start=$(date +%s)
commit_filter=()
[[ -n "$sign" ]] && commit_filter=(--commit-filter 'git commit-tree -S "$@"')
FILTER_BRANCH_SQUELCH_WARNING=1 git filter-branch -f \
    --original refs/kenoma-rewrite-original \
    "${commit_filter[@]}" \
    --index-filter "git rm -q -r --cached --ignore-unmatch --pathspec-from-file='$work/paths'" \
    -- "refs/heads/$branch" "^$base" >"$work/filter.log" 2>&1 \
    || { cat "$work/filter.log" >&2; fail "git filter-branch"; }
end=$(date +%s)
new=$(git rev-parse "refs/heads/$branch")
echo "rewrite.sh: rewritten in $((end - start)) s: $old -> $new"

# 1. Shape and metadata.
git merge-base --is-ancestor "$base" "$new" || fail "the base is no longer an ancestor"
[[ "$(git rev-list --count "$base..$new")" == "$commits" ]] || fail "the number of commits changed"
meta "$new" | sha256sum | cmp -s - "$work/meta-old" || fail "authors, committers, dates or messages changed"

# 2. Commit by commit: only listed paths differ.
git rev-list --topo-order --reverse "$new" "^$base" > "$work/commits-new"
[[ $(wc -l < "$work/commits-new") == $(wc -l < "$work/commits-old") ]] || fail "commit lists differ in length"
paste -d ' ' "$work/commits-old" "$work/commits-new" | while read -r a b; do
    git diff-tree -r --no-renames --name-only "$a" "$b"
done | sort -u > "$work/changed"
extra=$(comm -23 "$work/changed" "$work/paths")
[[ -z "$extra" ]] || fail "commits changed at paths not in the list: $(head -5 <<< "$extra")"
echo "rewrite.sh: check 2: every commit equals its original apart from $(wc -l < "$work/changed") listed paths"

# 3. No listed path after the base.
git log -m --name-only --format= "$new" "^$base" | sort -u > "$work/paths-new"
left=$(comm -12 "$work/paths-new" "$work/paths")
[[ -z "$left" ]] || fail "listed paths still in the history: $(head -5 <<< "$left")"

# 4. No removed blob reachable under any name, except blobs the base itself
# already publishes (the same bytes under another name on main: reported, not
# failed, since a rewrite after the base cannot change them).
git rev-list --objects "$new" | cut -d ' ' -f 1 | sort -u > "$work/reachable"
git rev-list --objects "$base" | cut -d ' ' -f 1 | sort -u > "$work/published"
kept=$(comm -12 "$work/reachable" "$work/blobs" | comm -23 - "$work/published")
public=$(comm -12 "$work/blobs" "$work/published")
if [[ -n "$public" ]]; then
    echo "rewrite.sh: note: $(wc -l <<< "$public") removed blob(s) are already published by the base under other names:"
    git rev-list --objects "$base" | grep -F -f <(printf '%s\n' "$public") | sed 's/^/    /' || true
fi
if [[ -n "$kept" ]]; then
    git rev-list --objects "$new" | grep -F -f <(printf '%s\n' "$kept") >&2 || true
    fail "$(wc -l <<< "$kept") removed blob(s) still reachable (names above)"
fi
echo "rewrite.sh: checks 3-4: no listed path after the base; none of the $(wc -l < "$work/blobs") removed blob versions is reachable except those the base publishes"

# 5. The final tree.
git diff --no-renames --name-status "$old" "$new" > "$work/final"
awk -F'\t' '$1 != "D"' "$work/final" | grep -q . && fail "the final tree gained or changed files"
cut -f 2 "$work/final" | sort | comm -23 - "$work/paths" | grep -q . && fail "the final tree lost unlisted files"
if [[ -n "$sign" ]]; then
    unsigned=$(git log --format='%H %G?' "$new" "^$base" | awk '$2 != "G" { n++ } END { print n+0 }')
    [[ "$unsigned" == 0 ]] || fail "$unsigned rewritten commit(s) lack a good signature"
    echo "rewrite.sh: every rewritten commit carries a good signature"
fi
echo "rewrite.sh: checks 1-5 passed; the final tree differs from the original by $(wc -l < "$work/final") deletion(s) of listed paths"
echo "rewrite.sh: original tip kept as refs/kenoma-rewrite-original/heads/$branch"
