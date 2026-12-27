#!/bin/sh
# Install mcp-chinese-dict-search on Linux or macOS.
#
# Copies mcp-chinese-dict-search, evaluate-semantic, and LICENSE to ~/.local/bin
# (or --install-dir), verifies SHA256SUMS when present, and prints the MCP client
# entry. Dictionary data is never copied.

set -eu

HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BIN_NAME="mcp-chinese-dict-search"
EVAL_NAME="evaluate-semantic"
INSTALL_DIR="${HOME}/.local/bin"
DATA_PATH=""

usage() {
    cat <<EOF
Usage: install.sh [--data <path>] [--install-dir <dir>]

  --data <path>        Path to the dictionary .zip or its extracted directory.
  --install-dir <dir>  Destination directory (default: ~/.local/bin).

The script verifies SHA256SUMS when present, copies the binaries and LICENSE,
and prints the MCP client entry. Dictionary data is not copied.
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --data)
            [ $# -ge 2 ] || { echo "install.sh: --data needs a path" >&2; exit 2; }
            DATA_PATH=$2
            shift 2
            ;;
        --data=*)
            DATA_PATH=${1#*=}
            shift
            ;;
        --install-dir)
            [ $# -ge 2 ] || { echo "install.sh: --install-dir needs a path" >&2; exit 2; }
            INSTALL_DIR=$2
            shift 2
            ;;
        --install-dir=*)
            INSTALL_DIR=${1#*=}
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "install.sh: unknown argument: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

for file in "$BIN_NAME" "$EVAL_NAME" LICENSE; do
    if [ ! -f "$HERE/$file" ]; then
        echo "install.sh: $file was not found beside install.sh" >&2
        exit 1
    fi
done

if [ -f "$HERE/SHA256SUMS" ]; then
    if command -v shasum >/dev/null 2>&1; then
        (cd "$HERE" && shasum -a 256 -c SHA256SUMS >/dev/null) || {
            echo "install.sh: SHA256SUMS verification failed" >&2
            exit 1
        }
    elif command -v sha256sum >/dev/null 2>&1; then
        (cd "$HERE" && sha256sum -c SHA256SUMS >/dev/null) || {
            echo "install.sh: SHA256SUMS verification failed" >&2
            exit 1
        }
    else
        echo "install.sh: neither shasum nor sha256sum found; skipping verification" >&2
    fi
else
    echo "install.sh: SHA256SUMS not found beside install.sh; skipping verification" >&2
fi

mkdir -p "$INSTALL_DIR"
INSTALL_DIR=$(CDPATH= cd -- "$INSTALL_DIR" && pwd)
install -m 755 "$HERE/$BIN_NAME" "$INSTALL_DIR/$BIN_NAME"
install -m 755 "$HERE/$EVAL_NAME" "$INSTALL_DIR/$EVAL_NAME"
install -m 644 "$HERE/LICENSE" "$INSTALL_DIR/LICENSE"

if [ -z "$DATA_PATH" ]; then
    printf 'Path to the dictionary .zip (or its extracted directory): '
    IFS= read -r DATA_PATH || DATA_PATH=""
fi
DATA_PATH=$(printf '%s' "$DATA_PATH" | tr -d '"')
if [ -z "$DATA_PATH" ]; then
    echo "install.sh: a dictionary path is required; pass --data <path>" >&2
    exit 2
fi

if [ ! -e "$DATA_PATH" ]; then
    echo "install.sh: warning: the data path does not exist yet: $DATA_PATH" >&2
    echo "install.sh: the client entry is printed anyway; correct the path before starting the client." >&2
fi

INSTALLED="$INSTALL_DIR/$BIN_NAME"

cat <<EOF

Installed to: $INSTALL_DIR
Binaries:     $BIN_NAME, $EVAL_NAME
The dictionary itself was not copied; it remains at: $DATA_PATH

Claude Code (~/.claude.json mcpServers) or any client that reads mcpServers JSON:

{
  "mcpServers": {
    "chinese-medicine-dictionary": {
      "command": "$INSTALLED",
      "args": ["--data", "$DATA_PATH"]
    }
  }
}

OpenCode (opencode.jsonc, mcp.servers; protocol is optional):

{
  "mcp": {
    "servers": {
      "chinese-medicine-dictionary": {
        "type": "local",
        "command": ["$INSTALLED", "--data", "$DATA_PATH"],
        "protocol": "legacy"
      }
    }
  }
}

DeepSeek Harness (YAML patch; append to \$DSH_HOME/profiles/<profile>/cordis.patch.yml,
default ~/.dsh):

- insert:
    - id: mcp-server-chinese-dict
      name: '@deepseek-ai/dsh-mcp-manager/server'
      config:
        serverName: chinese-medicine-dictionary
        transport: stdio
        command: '$INSTALLED'
        args:
          - --data
          - '$DATA_PATH'

See INSTALL-unix.md for the full client setup and the semantic options.
EOF
