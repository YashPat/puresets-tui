#!/usr/bin/env bash
# Release main as a new version and install it as the app you use day to day.
#
#   scripts/release.sh patch|minor|major|X.Y.Z
#
# Checks that main is clean and passing, bumps the version in Cargo.toml,
# commits and tags it (vX.Y.Z), copies the live data file into a backups
# folder next to it, installs the release build, then pushes main and the tag.
# Roll back with scripts/rollback.sh.
set -euo pipefail

die() { echo "release: $*" >&2; exit 1; }

[[ $# -eq 1 ]] || die "usage: scripts/release.sh patch|minor|major|X.Y.Z"
cd "$(git rev-parse --show-toplevel)"

# --- Preconditions -----------------------------------------------------------
[[ "$(git branch --show-current)" == main ]] || die "switch to main first"
[[ -z "$(git status --porcelain)" ]] || die "working tree has uncommitted changes"
git fetch --quiet origin main
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] \
  || die "main differs from origin/main; pull or push first"

current=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
[[ "$current" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]] || die "can't read version from Cargo.toml"
major=${BASH_REMATCH[1]} minor=${BASH_REMATCH[2]} patch=${BASH_REMATCH[3]}

case "$1" in
  patch) next="$major.$minor.$((patch + 1))" ;;
  minor) next="$major.$((minor + 1)).0" ;;
  major) next="$((major + 1)).0.0" ;;
  *)
    [[ "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "'$1' is not patch, minor, major or X.Y.Z"
    next=$1
    ;;
esac
tag="v$next"
git rev-parse --quiet --verify "refs/tags/$tag" >/dev/null && die "tag $tag already exists"

echo "release: $current -> $next"
echo "release: checking fmt, clippy and tests"
cargo fmt --check
cargo clippy --all-targets --quiet -- -D warnings
cargo test --quiet

# --- Bump, commit, tag -------------------------------------------------------
# Only the [package] version line: the first `version = ` at column 0.
awk -v v="$next" \
  '!done && /^version = ".*"$/ { print "version = \"" v "\""; done = 1; next } { print }' \
  Cargo.toml > Cargo.toml.new
mv Cargo.toml.new Cargo.toml
grep -q "^version = \"$next\"$" Cargo.toml || die "failed to write version $next to Cargo.toml"
cargo check --quiet # refreshes Cargo.lock with the new version
git add Cargo.toml Cargo.lock
git commit --quiet -m "Release $tag"
git tag -a "$tag" -m "PureSets TUI $tag"

# --- Back up the live data file ---------------------------------------------
# Same lookup as Storage::default_location in a release build.
if [[ -n "${PURESETS_DATA:-}" ]]; then
  data=$PURESETS_DATA
elif [[ "$(uname)" == Darwin ]]; then
  data="$HOME/Library/Application Support/puresets/data.json"
else
  data="${XDG_DATA_HOME:-$HOME/.local/share}/puresets/data.json"
fi
if [[ -f "$data" ]]; then
  backups="$(dirname "$data")/backups"
  mkdir -p "$backups"
  backup="$backups/data-v$current-$(date +%Y%m%d-%H%M%S).json"
  cp -p "$data" "$backup"
  echo "release: backed up data to $backup"
else
  echo "release: no data file at $data yet; nothing to back up"
fi

# --- Install and publish -----------------------------------------------------
cargo install --quiet --locked --path . --force
echo "release: installed $("${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin/puresets-tui" --version)"

git push --quiet --atomic origin main "$tag" \
  || die "installed $tag, but pushing failed; run: git push --atomic origin main $tag"
echo "release: pushed main and $tag"

# --- Wait for CI -------------------------------------------------------------
# Local checks can miss what CI catches, so a release isn't done until CI
# passes on the pushed commit.
if command -v gh >/dev/null; then
  sha=$(git rev-parse HEAD)
  echo "release: waiting for CI on ${sha:0:7}"
  run=""
  for _ in $(seq 30); do
    run=$(gh run list --commit "$sha" --workflow CI --limit 1 \
      --json databaseId --jq '.[0].databaseId // empty')
    [[ -n "$run" ]] && break
    sleep 2
  done
  [[ -n "$run" ]] || die "no CI run appeared for $sha; check: gh run list"
  gh run watch "$run" --exit-status >/dev/null \
    || die "CI failed for $tag: gh run view $run --log-failed"
  echo "release: CI passed"
else
  echo "release: gh not found; check CI by hand before calling $tag done"
fi
