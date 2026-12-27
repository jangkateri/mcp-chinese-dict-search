# Linux and macOS installation

The Linux and macOS archives contain:

- `mcp-chinese-dict-search` — the MCP stdio server
- `evaluate-semantic` — the offline Rust evaluator
- `install.sh` — optional installer for Linux and macOS
- `README.md`, `BUILDING.md`, `CHANGELOG.md`, `LICENSE`
- `SHA256SUMS`

They do not contain dictionary data, model weights, caches, indexes, or pages.

## Install

Both archives include `install.sh`. It verifies `SHA256SUMS` (when a checksum tool is available),
copies `mcp-chinese-dict-search`, `evaluate-semantic`, and `LICENSE` to `~/.local/bin` (or
`--install-dir <dir>`), and prints the MCP client entry. It does not copy dictionary data:

```sh
tar -xzf mcp-chinese-dict-search-<version>-macos-universal.tar.gz
./install.sh --data /path/to/mcp-dict-data
```

Without `--data` it prompts for the path. The manual steps below are equivalent.

## Linux

The x64 archive is statically linked against musl:

```sh
tar -xzf mcp-chinese-dict-search-<version>-linux-x64.tar.gz
chmod +x mcp-chinese-dict-search evaluate-semantic
./mcp-chinese-dict-search --version
```

## macOS

The archive contains a universal binary for Apple Silicon (M1–M4) and Intel:

```sh
tar -xzf mcp-chinese-dict-search-<version>-macos-universal.tar.gz
chmod +x mcp-chinese-dict-search evaluate-semantic
./mcp-chinese-dict-search --version
```

The binary is not code-signed or notarized. If Gatekeeper quarantines a downloaded copy:

```sh
xattr -d com.apple.quarantine mcp-chinese-dict-search evaluate-semantic
```

or allow it from System Settings → Privacy & Security after the first launch attempt.

## Semantic setup

Install Ollama and a local embedding model:

```sh
ollama pull qwen3-embedding:0.6b
# or: ollama pull embeddinggemma:latest
```

Build or copy the semantic index as described in `README.md` and `BUILDING.md`.
For Qwen3, pass the matching profile:

```sh
./mcp-chinese-dict-search \
  --data /path/to/mcp-dict-data \
  --cache-dir /path/to/mcp-dict-semantic \
  --pages-dir /path/to/mcp-dict-pages \
  --embedding-model qwen3-embedding:0.6b \
  --embedding-profile /path/to/mcp-dict-semantic/profile.json
```

For EmbeddingGemma, omit `--embedding-profile` and use
`--embedding-model embeddinggemma:latest`.

Only loopback Ollama is accepted. The package version no longer invalidates an
index; dictionary content, model digest, dimensions, profile, index format, and
document version must match.

## Term-index export

For another server that resolves extracted terms against this dictionary:

```sh
./mcp-chinese-dict-search \
  --data /path/to/mcp-dict-data \
  --export-term-index /path/to/term-index.json
```

The export covers the main dictionary and all four appendices and exits without
reading stdin or contacting Ollama. The file is derived from the copyrighted
dictionary; keep it out of git and release archives.

## Configure the MCP client

The server is a stdio process. Use absolute paths; a quoted argument may contain spaces. A
convenient install location on macOS and Linux is `~/.local/bin`:

```sh
mkdir -p ~/.local/bin
install -m 755 mcp-chinese-dict-search evaluate-semantic ~/.local/bin/
```

Arguments used by every client block below; omit the semantic ones for a purely lexical client:

```text
--data /path/to/mcp-dict-data
--pages-dir /path/to/mcp-dict-pages
--cache-dir /path/to/mcp-dict-semantic
--embedding-model embeddinggemma:latest
--ollama-url http://127.0.0.1:11434
```

For Qwen3, use `--embedding-model qwen3-embedding:0.6b` and add `--embedding-profile` if the index
was built with one. Add `--require-semantic` to fail startup instead of falling back to lexical
search when Ollama or the index is unavailable.

### Claude Code

User scope, then verify:

```sh
claude mcp add --scope user chinese-medicine-dictionary -- \
  "$HOME/.local/bin/mcp-chinese-dict-search" \
  --data "$HOME/mcp-dict-data" \
  --pages-dir "$HOME/mcp-dict-pages" \
  --cache-dir "$HOME/mcp-dict-semantic" \
  --embedding-model embeddinggemma:latest \
  --ollama-url http://127.0.0.1:11434
claude mcp list
```

`--scope project` writes `.mcp.json` in the repository instead; `--scope local` keeps the entry to
the current project for this user. Inside a session, `/mcp` lists the server and reconnects it. The
equivalent user entry is the top-level `mcpServers` object in `~/.claude.json`:

```json
{
  "mcpServers": {
    "chinese-medicine-dictionary": {
      "command": "/Users/you/.local/bin/mcp-chinese-dict-search",
      "args": [
        "--data", "/Users/you/mcp-dict-data",
        "--pages-dir", "/Users/you/mcp-dict-pages",
        "--cache-dir", "/Users/you/mcp-dict-semantic",
        "--embedding-model", "embeddinggemma:latest",
        "--ollama-url", "http://127.0.0.1:11434"
      ]
    }
  }
}
```

On Linux, replace `/Users/you` with your home directory.

### OpenCode

Current OpenCode (V2) reads `opencode.jsonc` in the project, or the global
`~/.config/opencode/opencode.jsonc`, and expects servers under `mcp.servers`. A local server takes
the executable followed by its arguments in one `command` array:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "chinese-medicine-dictionary": {
        "type": "local",
        "command": [
          "/Users/you/.local/bin/mcp-chinese-dict-search",
          "--data", "/Users/you/mcp-dict-data",
          "--pages-dir", "/Users/you/mcp-dict-pages",
          "--cache-dir", "/Users/you/mcp-dict-semantic",
          "--embedding-model", "embeddinggemma:latest",
          "--ollama-url", "http://127.0.0.1:11434"
        ],
        "protocol": "legacy"
      }
    }
  }
}
```

`protocol: "legacy"` skips OpenCode's probe for the 2026-07-28 revision; this server negotiates the
legacy `initialize` handshake (2025-11-25) and falls back automatically, so the field is optional.
Use `disabled` (not `enabled`) to keep the entry without connecting it, and `environment` for
variables. The CLI writes the same entry (`--global` selects the global configuration, `--env`
passes variables):

```sh
opencode mcp add chinese-medicine-dictionary -- \
  "$HOME/.local/bin/mcp-chinese-dict-search" \
  --data "$HOME/mcp-dict-data" \
  --pages-dir "$HOME/mcp-dict-pages" \
  --cache-dir "$HOME/mcp-dict-semantic" \
  --embedding-model embeddinggemma:latest \
  --ollama-url http://127.0.0.1:11434
opencode mcp list
```

Inside the TUI, `/mcps` lists the server. Older OpenCode releases placed server names directly under
`mcp` instead of `mcp.servers`.

### DeepSeek Harness (`dsh`)

The Web and Desktop profiles mount the MCP server manager. Declare the server as its own
`@deepseek-ai/dsh-mcp-manager/server` row in `$DSH_HOME/profiles/<profile>/cordis.patch.yml`
(`$DSH_HOME` defaults to `~/.dsh`; use `$DSH_HOME/cordis.patch.yml` for every profile). Keep any
existing rows and add this block:

```yaml
- insert:
    - id: mcp-server-chinese-dict
      name: '@deepseek-ai/dsh-mcp-manager/server'
      config:
        serverName: chinese-medicine-dictionary
        transport: stdio
        command: '/Users/you/.local/bin/mcp-chinese-dict-search'
        args:
          - --data
          - '/Users/you/mcp-dict-data'
          - --pages-dir
          - '/Users/you/mcp-dict-pages'
          - --cache-dir
          - '/Users/you/mcp-dict-semantic'
          - --embedding-model
          - embeddinggemma:latest
          - --ollama-url
          - 'http://127.0.0.1:11434'
```

On DSH 0.3.0 and later, Settings → Plugins → Experimental plugins → Connectors → Add MCP server
writes a row of the same form (`mcp-server-<id>`) and is an alternative to editing YAML. The plain
`@deepseek-ai/dsh-mcp-client` plugin row remains available for pinned compositions and agent
presets; the manager/server row is what the Connectors form saves and lets one server be edited
without restating the others. `dsh --profile <profile> --dump-config` shows whether the row was
composed. DSH strips inherited variables whose names contain `TOKEN`, `KEY`, `SECRET`, or `PASSWORD`,
and every `DSH_*` variable, before starting a stdio server; pass anything the server needs in `env`.

The tools register as `mcp__chinese-medicine-dictionary__search_dictionary`,
`mcp__chinese-medicine-dictionary__get_entry`,
`mcp__chinese-medicine-dictionary__related_entries`,
`mcp__chinese-medicine-dictionary__render_graph`,
`mcp__chinese-medicine-dictionary__related_network`, and
`mcp__chinese-medicine-dictionary__render_network`. DSH supports MCP tools and resources, but not
prompt templates, so the `citation` prompt is unavailable there; the server instruction
`tcm citation <anchor>` still maps to `get_entry`.

Any other MCP client that supports stdio servers can launch the binary with the same arguments;
use the `mcpServers` JSON block above. Keep the dictionary and caches private; they are derived
from supplied copyrighted data.
