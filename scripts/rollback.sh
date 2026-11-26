#!/usr/bin/env bash
# Reinstall an earlier release as the app you use day to day.
#
#   scripts/rollback.sh            # list releases
#   scripts/rollback.sh v0.2.0     # install that release
#
# Builds the tag in a temporary worktree, so your checkout is left alone.
# The data file is left alone too. If the older build says the file was
# written by a newer PureSets, restore a backup from the backups folder next to
# the data file (sets logged since that backup are lost).
set -euo pipefail

die() { echo "rollback: $*" >&2; exit 1; }

cd "$(git rev-parse --show-toplevel)"

if [[ $# -eq 0 ]]; then
  echo "Releases (newest first):"
  git tag --list 'v*' --sort=-v:refname
  exit 0
fi
[[ $# -eq 1 ]] || die "usage: scripts/rollback.sh [vX.Y.Z]"

tag=$1
git rev-parse --quiet --verify "refs/tags/$tag" >/dev/null \
  || die "no tag $tag; run without arguments to list releases"

worktree=$(mktemp -d)
trap 'git worktree remove --force "$worktree" >/dev/null 2>&1 || true' EXIT
git worktree add --quiet --detach "$worktree" "$tag"

cargo install --quiet --locked --path "$worktree" --force
echo "rollback: installed $("${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin/puresets-tui" --version)"
