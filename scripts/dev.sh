#!/usr/bin/env bash
# Build, test or run Daybreak with the Sunrise launcher's own Rust.
set -euo pipefail
RUST="$HOME/.local/share/sunrise/launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin"
TOOLS="$HOME/.cache/daybreak"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION_DIR="$HOME/.local/share/sunrise/launcher/versions/nightly-2026-11-20-9425651"
export PATH="$TOOLS/bin:$RUST:$PATH"
cd "$ROOT"
case "${1:-build}" in
  build) cargo-sunrise-mod sunrise-mod build ;;
  check) shift; cargo-sunrise-mod sunrise-mod check "$@" ;;
  test) shift; cargo test "$@" ;;
  run)
    shift
    # The newest mod tool builds the release, but the Nightly only starts mods built by its own tool, and that one
    # refuses page.toml. So it gets a copy with just the mod in it, sharing this folder's target/.
    COPY="$ROOT/target/run-copy"
    rm -rf "$COPY" && mkdir -p "$COPY"
    cp -r sunrise-mod.toml Cargo.toml Cargo.lock src assets icon.png .gitignore "$COPY/"
    ln -s "$ROOT/.sunrise" "$COPY/.sunrise"
    mkdir -p "$COPY/target" && ln -s "$ROOT/target/sunrise-mod" "$COPY/target/sunrise-mod"
    # Wayland cannot hide a window, so --offscreen only works through X11.
    [[ " $* " == *" --offscreen "* ]] && unset WAYLAND_DISPLAY
    cd "$COPY"
    RES="$(dirname "$(find "$VERSION_DIR/.local" -maxdepth 4 -name sunrise-resources.json | head -1)")"
    exec "$TOOLS/nightly/cargo-sunrise-mod" sunrise-mod run --resources "$RES" -- "$@" ;;
  ctl) shift; exec "$VERSION_DIR/sunrise-ctl" --socket "${DAYBREAK_SOCKET:-$XDG_RUNTIME_DIR/daybreak-dev.sock}" "$@" ;;
  *) echo "usage: scripts/dev.sh build|check|test|run [game args]|ctl [command]" >&2; exit 2 ;;
esac