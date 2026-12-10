#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
PROJECT="$ROOT/toolset"
MANIFEST="$PROJECT/Cargo.toml"
TARGET="$PROJECT/target"
BINARY="$TARGET/release/xenoblade-bdat-studio"
STAMP="$TARGET/.bdat-studio-sources.sha256"
RELEASE_MODE=0
if [[ ${1:-} == --release ]]; then
  RELEASE_MODE=1
  shift
  if [[ $# -ne 0 ]]; then printf 'Usage: %s --release\n' "$0" >&2; exit 2; fi
fi

if [[ ! -f "$MANIFEST" ]]; then printf 'ERROR: missing toolset/Cargo.toml\n' >&2; exit 1; fi
for executable in cargo sha256sum find sort xargs rustc; do
  if ! command -v "$executable" >/dev/null 2>&1; then
    printf 'ERROR: required build tool not found: %s\n' "$executable" >&2
    exit 127
  fi
done

source_signature() {
  (
    cd -- "$PROJECT"
    find src -type f -print0
    if [[ -d assets ]]; then find assets -type f -print0; fi
    for file in Cargo.toml Cargo.lock build.rs .cargo/config.toml; do
      if [[ -f "$file" ]]; then printf '%s\0' "$file"; fi
    done
  ) | (cd -- "$PROJECT" && sort -z | xargs -0 -r sha256sum | sha256sum | cut -d ' ' -f 1)
}

# An installed cross target alone is insufficient: the linker is also required.
WINDOWS_AVAILABLE=0
WINDOWS_TARGET=x86_64-pc-windows-gnu
if [[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] &&
   command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  WINDOWS_LIBDIR="$(rustc --print target-libdir --target "$WINDOWS_TARGET" 2>/dev/null || true)"
  if [[ -d "$WINDOWS_LIBDIR" ]] && compgen -G "$WINDOWS_LIBDIR/libstd-*.rlib" >/dev/null; then
    WINDOWS_AVAILABLE=1
  fi
fi
if [[ "${BDAT_SKIP_WINDOWS:-0}" == 1 ]]; then WINDOWS_AVAILABLE=0; fi
if [[ "$RELEASE_MODE" == 1 && "$WINDOWS_AVAILABLE" != 1 ]]; then
  printf 'ERROR: dual release requires an x86_64 Linux host, MinGW-w64 compiler and Rust target %s.\n' "$WINDOWS_TARGET" >&2
  printf 'On CachyOS: install mingw-w64-gcc; then rustup target add %s\n' "$WINDOWS_TARGET" >&2
  exit 1
fi

mkdir -p -- "$TARGET"
CURRENT="$(source_signature)"
PREVIOUS=""
if [[ -f "$STAMP" ]]; then IFS= read -r PREVIOUS < "$STAMP" || :; fi
if [[ -f "$BINARY" && "$CURRENT" != "$PREVIOUS" ]]; then
  printf 'Source changes detected; rebuilding Linux application.\n'
  cargo clean --release --package xenoblade-bdat-studio --manifest-path "$MANIFEST" --target-dir "$TARGET"
fi
cargo build --release --manifest-path "$MANIFEST" --target-dir "$TARGET"
if [[ ! -s "$BINARY" || ! -x "$BINARY" ]]; then
  printf 'ERROR: Cargo returned successfully but the Linux executable is missing.\n' >&2
  exit 1
fi
printf '%s\n' "$CURRENT" > "$STAMP.tmp"
mv -f -- "$STAMP.tmp" "$STAMP"

# GNU dlltool delegates to an assembler that can split temporary output paths on
# whitespace. Keep Windows intermediate artifacts in a per-project, space-free
# cache; the application sources and distributable executables remain in toolset/.
windows_cache_dir() {
  local base="${BDAT_WINDOWS_BUILD_CACHE:-${XDG_CACHE_HOME:-}}"
  if [[ -z "$base" || "$base" != /* || "$base" =~ [[:space:]] ]]; then
    base="${HOME:-}/.cache"
  fi
  if [[ "$base" != /* || "$base" =~ [[:space:]] ]]; then
    printf 'ERROR: Set BDAT_WINDOWS_BUILD_CACHE to an absolute path without whitespace for MinGW cross-builds.\n' >&2
    return 1
  fi
  local project_key
  project_key="$(printf '%s' "$PROJECT" | sha256sum | cut -c1-16)"
  printf '%s/unburger-bdat-studio/windows-cross/%s\n' "${base%/}" "$project_key"
}

WINDOWS_OK=0
if [[ "$WINDOWS_AVAILABLE" == 1 ]]; then
  WINDOWS_BUILD_DIR="$(windows_cache_dir)"
  mkdir -p -- "$WINDOWS_BUILD_DIR"
  WINDOWS_BINARY="$WINDOWS_BUILD_DIR/$WINDOWS_TARGET/release/xenoblade-bdat-studio.exe"
  WINDOWS_STAMP="$TARGET/.bdat-studio-windows-sources.sha256"
  WINDOWS_PREVIOUS=""
  if [[ -f "$WINDOWS_STAMP" ]]; then IFS= read -r WINDOWS_PREVIOUS < "$WINDOWS_STAMP" || :; fi
  if [[ -f "$WINDOWS_BINARY" && "$CURRENT" != "$WINDOWS_PREVIOUS" ]]; then
    cargo clean --release --target "$WINDOWS_TARGET" --package xenoblade-bdat-studio --manifest-path "$MANIFEST" --target-dir "$WINDOWS_BUILD_DIR"
  fi
  printf 'Checking Windows GNU build (space-free intermediate directory)…\n'
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
  if cargo build --release --target "$WINDOWS_TARGET" --manifest-path "$MANIFEST" --target-dir "$WINDOWS_BUILD_DIR" && [[ -s "$WINDOWS_BINARY" ]]; then
    WINDOWS_OK=1
    printf '%s\n' "$CURRENT" > "$WINDOWS_STAMP.tmp"
    mv -f -- "$WINDOWS_STAMP.tmp" "$WINDOWS_STAMP"
  else
    printf 'ERROR: Windows cross-build failed. Linux build remains available.\n' >&2
    exit 1
  fi
else
  printf 'Windows cross-build skipped: install mingw-w64-gcc and rustup target add %s.\n' "$WINDOWS_TARGET" >&2
fi

# Release copies are independent of Cargo target files and contain no game data.
mkdir -p -- "$PROJECT/dist/linux-x86_64"
LINUX_STAGE="$PROJECT/dist/linux-x86_64/.xenoblade-bdat-studio.staged"
install -m 755 "$BINARY" "$LINUX_STAGE"
mv -f -- "$LINUX_STAGE" "$PROJECT/dist/linux-x86_64/xenoblade-bdat-studio"
if [[ "$WINDOWS_OK" == 1 ]]; then
  mkdir -p -- "$PROJECT/dist/windows-x86_64"
  WINDOWS_STAGE="$PROJECT/dist/windows-x86_64/.xenoblade-bdat-studio.exe.staged"
  install -m 644 "$WINDOWS_BINARY" "$WINDOWS_STAGE"
  mv -f -- "$WINDOWS_STAGE" "$PROJECT/dist/windows-x86_64/xenoblade-bdat-studio.exe"
fi
if [[ "$RELEASE_MODE" == 1 ]]; then
  printf 'Linux and Windows executables built in toolset/dist/. Backend supplied separately.\n'
  exit 0
fi
exec "$BINARY" "$@"
