#!/bin/bash
# Bind transparent symlinks in ~/bin to this repository (and optional fork repos).
# No hidden argument-injecting wrappers — every command points directly to its binary.

set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${BIN_DIR:-$HOME/bin}"
WSJTX_DIR="${WSJTX_DIR:-/mnt/nvme/open-source/wsjtx}"
NOT1MM_DIR="${NOT1MM_DIR:-/mnt/nvme/open-source/not1mm}"

mkdir -p "$BIN_DIR"

link_bin() {
    local name="$1"
    local target="$2"
    if [ -e "$target" ]; then
        ln -sfn "$target" "$BIN_DIR/$name"
        printf "  %-16s -> %s\n" "$BIN_DIR/$name" "$target"
    else
        printf "  %-16s [SKIPPED, target not built/found: %s]\n" "$BIN_DIR/$name" "$target"
    fi
}

echo "Installing symlinks into $BIN_DIR:"
link_bin "ft710-server" "$REPO_DIR/ft710-ctl/target/release/server"
link_bin "cw-tui"       "$REPO_DIR/ft710-ctl/target/release/cw-tui"
link_bin "hamlog"       "$REPO_DIR/hamlog/hamlog"
link_bin "qsolog"       "$BIN_DIR/qsolog.AppImage"
link_bin "ft8-tui"      "$WSJTX_DIR/ft8-tui/target/release/ft8-tui"
link_bin "not1mm"       "$NOT1MM_DIR/venv/bin/not1mm"

# Pure pass-through shorthand for `qsolog --adimark "$@"` (no hidden default file)
cat > "$BIN_DIR/adimark" <<'EOF'
#!/bin/bash
exec "$HOME/bin/qsolog" --adimark "$@"
EOF
chmod +x "$BIN_DIR/adimark"
printf "  %-16s -> pass-through: qsolog --adimark \"\$@\"\n" "$BIN_DIR/adimark"

echo "Done."
