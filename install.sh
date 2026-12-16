#!/usr/bin/env bash
# One-command install of the delivering-tickets skill (macOS, Linux, Git Bash on Windows).
#   curl -fsSL <raw>/install.sh | bash                            # global: every project on this machine
#   curl -fsSL <raw>/install.sh | bash -s -- --project            # this project only (run from its root)
#   curl -fsSL <raw>/install.sh | bash -s -- --project --dir PATH # another project
#   ... --dry-run                                                  # fetch the skill and dt, then print the plan only
# Env: DT_REPO (git URL), DT_REF (branch or tag, default main), DT_RELEASE_BASE (mirror of the release downloads).
set -euo pipefail

REPO="${DT_REPO:-https://github.com/LuongCongThanh/delivery-ticket.git}"
REF="${DT_REF:-main}"
RELEASES="${DT_RELEASE_BASE:-${REPO%.git}/releases/download}"
NAME="delivering-tickets"
SCOPE="global"
DIR="$PWD"
DRY_RUN=0

die() { echo "delivering-tickets: $*" >&2; exit 1; }
checksum() { if command -v sha256sum >/dev/null 2>&1; then sha256sum; else shasum -a 256; fi | cut -d ' ' -f 1; }

while [ $# -gt 0 ]; do
  case "$1" in
    --project) SCOPE="project" ;;
    --global) SCOPE="global" ;;
    --dir) [ $# -ge 2 ] || die "--dir needs a path"; DIR="$2"; shift ;;
    --dry-run) DRY_RUN=1 ;;
    -h|--help) sed -n '2,7p' "$0" 2>/dev/null || true; exit 0 ;;
    *) die "unknown option: $1" ;;
  esac
  shift
done

command -v git >/dev/null 2>&1 || die "git is required"

# The names dt.sh and the release files use.
EXE="" OS="" CPU=""
case "$(uname -s)" in
  Darwin) OS=macos ;;
  Linux) OS=linux ;;
  MINGW*|MSYS*|CYGWIN*) OS=windows EXE=.exe ;;
esac
CPU="$(uname -m)"
case "$OS ${PROCESSOR_IDENTIFIER:-}" in "windows ARM"*) CPU=arm64 ;; esac
case "$CPU" in
  x86_64|amd64) CPU=x64 ;;
  arm64|aarch64) CPU=arm64 ;;
esac
ASSET="dt-$OS-$CPU$EXE"

# fetch <release version> <file name> <target>: gh reads a private repo that curl cannot.
# The shell opens the target, because curl for Windows cannot open every path with accents.
fetch() {
  curl -fsSL "$RELEASES/v$1/$2" 2>/dev/null >"$3" && return
  [ -z "${DT_RELEASE_BASE:-}" ] && command -v gh >/dev/null 2>&1 \
    && gh release download "v$1" --repo "${REPO%.git}" --pattern "$2" --output - 2>/dev/null >"$3"
}

# bin/dt of the skill: the release binary for this machine, or a build from source when there is none.
install_dt() {
  local version bin tmp sum
  version="$(tr -d '\r' <"$DEST/SKILL.md" | sed -n 's/^version: *//p' | head -n 1)"
  bin="$DEST/bin"
  mkdir -p "$bin"
  tmp="$(mktemp -d "$bin/new.XXXXXX")"
  trap 'rm -rf "$tmp"' RETURN EXIT
  if fetch "$version" SHA256SUMS "$tmp/SHA256SUMS"; then
    sum="$(tr -d '\r' <"$tmp/SHA256SUMS" | sed -n "s/^\([0-9a-f]\{64\}\) [ *]$ASSET\$/\1/p")"
    [ -n "$sum" ] || die "release v$version has no $ASSET"
    if [ -f "$bin/dt$EXE" ] && [ "$(checksum <"$bin/dt$EXE")" = "$sum" ]; then
      echo "DT $version is up to date"
    else
      echo "DOWNLOAD $ASSET $version"
      fetch "$version" "$ASSET" "$tmp/dt$EXE" || die "cannot download $ASSET of release v$version"
      [ "$(checksum <"$tmp/dt$EXE")" = "$sum" ] || die "$ASSET does not match the checksum of release v$version: nothing was installed"
      chmod +x "$tmp/dt$EXE"
      mv -f "$tmp/dt$EXE" "$bin/dt$EXE"
    fi
    mv -f "$tmp/SHA256SUMS" "$bin/SHA256SUMS"
  elif command -v cargo >/dev/null 2>&1; then
    echo "BUILD dt $version (release v$version cannot be downloaded)"
    cargo build --quiet --release --locked --manifest-path "$DEST/rust/Cargo.toml" --target-dir "$DEST/rust/target"
    rm -f "$bin/SHA256SUMS"
    cp "$DEST/rust/target/release/dt$EXE" "$tmp/dt$EXE"
    mv -f "$tmp/dt$EXE" "$bin/dt$EXE"
  else
    die "cannot download release v$version from $RELEASES, and there is no Rust toolchain to build it: check the connection and your access to the repo, or install Rust (https://rustup.rs), then rerun"
  fi
  rm -rf "$tmp"
  trap - RETURN EXIT
}

if [ "$SCOPE" = "project" ]; then
  [ -d "$DIR" ] || die "project folder not found: $DIR"
  DIR="$(cd "$DIR" && pwd)"
  DEST="$DIR/.agents/skills/$NAME"
else
  DEST="${DT_HOME:-$HOME}/.agents/skills/$NAME"
fi

if [ -d "$DEST/.git" ]; then
  echo "UPDATE $DEST"
  git -C "$DEST" pull --ff-only --quiet
elif [ -e "$DEST" ]; then
  die "$DEST exists and is not a git clone of the skill: move it aside, then rerun"
else
  echo "CLONE $REPO ($REF) -> $DEST"
  mkdir -p "$(dirname "$DEST")"
  git clone --quiet --depth 1 --branch "$REF" "$REPO" "$DEST"
fi
install_dt

set -- install
[ "$DRY_RUN" = 1 ] || set -- "$@" --apply
[ "$SCOPE" = "global" ] || set -- "$@" --project --dir "$DIR"
"$DEST/bin/dt$EXE" "$@"

if [ "$DRY_RUN" = 1 ]; then
  echo "DRY RUN ($SCOPE): skill and dt fetched, nothing linked or installed. Rerun without --dry-run to apply."
else
  echo "DONE ($SCOPE). Restart your agent session so it loads the skill."
fi
