#!/usr/bin/env sh
set -eu

# Change <USER> to your GitHub username before pushing
REPO_SLUG="${NEKO_RP_REPO_SLUG:-<USER>/neko-rp}"
REPO_URL="https://github.com/${REPO_SLUG}.git"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
BIN_NAME="neko-rp"

say() {
  printf '%s\n' "$*"
}

err() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1
}

TMP_DIR="$(mktemp -d)"
cleanup() {
  if [ -n "$TMP_DIR" ] && [ -d "$TMP_DIR" ]; then
    rm -rf "$TMP_DIR"
  fi
}
trap cleanup EXIT INT TERM

install_binary() {
  src="$1"
  mkdir -p "$INSTALL_DIR"
  cp "$src" "$INSTALL_DIR/$BIN_NAME"
  chmod +x "$INSTALL_DIR/$BIN_NAME"
  say ""
  say "Installed $BIN_NAME to $INSTALL_DIR/$BIN_NAME"

  case ":${PATH:-}:" in
    *":$INSTALL_DIR:"*) ;;
    *)
      say ""
      say "Note: $INSTALL_DIR is not in your PATH yet."
      say "Add this line to your ~/.bashrc or ~/.zshrc:"
      say "  export PATH=\"$INSTALL_DIR:\$PATH\""
      ;;
  esac

  if ! need_cmd ollama; then
    say ""
    say "Tip: No Ollama detected yet. Install Ollama anytime, or run /install inside neko-rp:"
    say "  curl -fsSL https://ollama.com/install.sh | sh"
  fi

  say ""
  say "Run 'neko-rp' to launch, or 'neko-rp --scan' to detect local models."
}

# 1. If run inside a local repo checkout, build directly from source
if [ -f "./Cargo.toml" ] && grep -q 'name = "neko-rp"' "./Cargo.toml"; then
  need_cmd cargo || err "Rust (cargo) is required to build from a local checkout."
  say "Building neko-rp from local directory..."
  cargo build --release
  install_binary "./target/release/$BIN_NAME"
  exit 0
fi

# 2. On Linux x86_64, try prebuilt GitHub Release binary first (no Rust needed)
OS="$(uname -s)"
ARCH="$(uname -m)"
if [ "$OS" = "Linux" ] && [ "$ARCH" = "x86_64" ] && need_cmd curl && need_cmd tar; then
  ASSET_URL="https://github.com/${REPO_SLUG}/releases/latest/download/neko-rp-linux-x86_64.tar.gz"
  ARCHIVE="$TMP_DIR/neko-rp-linux-x86_64.tar.gz"
  say "Downloading prebuilt Linux binary from $REPO_SLUG..."
  if curl -fsSL "$ASSET_URL" -o "$ARCHIVE"; then
    tar -xzf "$ARCHIVE" -C "$TMP_DIR"
    if [ -f "$TMP_DIR/$BIN_NAME" ]; then
      install_binary "$TMP_DIR/$BIN_NAME"
      exit 0
    fi
  fi
  say "No prebuilt release found yet — falling back to building from source."
fi

# 3. Fallback: clone & build from source
if ! need_cmd cargo; then
  say "Rust (cargo) is not installed."
  say "Install it first with:"
  say "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  say "Then restart your terminal and re-run this script."
  exit 1
fi
need_cmd git || err "git is required to build from source."

say "Cloning $REPO_URL..."
git clone --depth 1 "$REPO_URL" "$TMP_DIR/neko-rp" || err "Failed to clone $REPO_URL"
(
  cd "$TMP_DIR/neko-rp"
  cargo build --release
)
install_binary "$TMP_DIR/neko-rp/target/release/$BIN_NAME"
