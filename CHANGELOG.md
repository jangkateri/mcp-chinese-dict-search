# Changelog

All notable changes to this project are documented here. The project follows
[Semantic Versioning](https://semver.org/).

## [0.7.2] — 2026-12-27

### Fixed

- **`dist/install.sh` printed the wrong DeepSeek Harness setup**: it emitted a single
  `mcpServers` JSON block for Claude Code, OpenCode, and DeepSeek Harness. DeepSeek Harness is
  configured through a YAML patch (`cordis.patch.yml`), and OpenCode uses its own `mcp.servers`
  shape. The script now prints one snippet per client: `mcpServers` JSON for Claude Code,
  `opencode.jsonc` `mcp.servers` JSON for OpenCode, and the
  `@deepseek-ai/dsh-mcp-manager/server` `- insert:` YAML row for DeepSeek Harness, matching
  `dist/INSTALL-unix.md`.

### Verification

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`.
- `install.sh` output checked on macOS: YAML block parses, checksum verification passes, the
  installed binary reports 0.7.2.
- Existing Qwen3 and EmbeddingGemma semantic indexes report `status: active`; no dictionary or
  vector data changed.

## [0.7.1] — 2026-12-27

### Added

- **macOS universal release asset** (`mcp-chinese-dict-search-0.7.1-macos-universal.tar.gz`) for
  Apple Silicon (M1–M4) and Intel; the archive carries both binaries, `install.sh`,
  `INSTALL-unix.md`, the docs, `LICENSE`, and `SHA256SUMS`.
- **`dist/install.sh`**, a POSIX installer shared by Linux and macOS: verifies `SHA256SUMS`, copies
  the binaries and `LICENSE` to `~/.local/bin` (or `--install-dir`), and prints the MCP client
  entry; it never copies dictionary data.
- **`dist/linux-x64/` and `dist/macos-universal/`** prebuilt bundles beside the Windows bundle,
  mirroring their release archives; `dist/` now carries executables for all three platforms.
- A **`windows-x64` job** in `.github/workflows/release-platforms.yml` builds the Windows archive
  on `windows-latest` with the MSVC target; the Linux and macOS archive jobs now package
  `install.sh`.

### Changed

- `dist/INSTALL-unix.md` now documents the MCP client setup for Claude Code, OpenCode, and
  DeepSeek Harness on Linux and macOS, and the `install.sh` step.
- `dist/INSTALL.md` and `README.md` updated to the current client shapes: OpenCode V2
  `mcp.servers` with optional `protocol: "legacy"`, and DeepSeek Harness
  `@deepseek-ai/dsh-mcp-manager/server` rows in `$DSH_HOME/profiles/<profile>/cordis.patch.yml`
  (with the Connectors tab as the alternative).
- `BUILDING.md` documents the cross-platform `dist/` layout and the archive staging recipe;
  `dist/SHA256SUMS.txt` refreshed for the Windows bundle.
- `tests/dist_bundle.rs` guards the Unix executables, `install.sh`, and its checksum file.

### Verification

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`.
- `install.sh` verified on macOS: checksum verification passes, the installed binary reports
  0.7.1, and a tampered file is rejected.
- Semantic indexes unchanged: existing Qwen3 (1024 dimensions, 7,042 records) and EmbeddingGemma
  (768 dimensions, 7,042 records) indexes report `status: active` against the 0.7.1 binary; no
  dictionary or vector data changed.

## [0.7.0] — 2026-11-29

### Added

- **`--export-term-index <path>`** writes a deterministic, sorted JSON term index for another
  server: normalized tone-numbered and toneless pinyin keys, Han simplified/traditional forms,
  display headword, a `get_entry` locator, and the source. A key shared by several entries emits
  one record per target. The mode includes main entries and all four appendices, falls back to
  normalized headwords/terms/identifiers when pinyin is absent, verifies every locator through
  `get_entry` before writing, reports record counts by source on stderr, and is mutually exclusive
  with the other build modes. The output is derived from the copyrighted dictionary and is
  git-ignored (`term-index*.json`).
- **Published `SEMANTIC-INDEX-FORMAT.md`**, the normative `MCDSEM01` version 1 specification:
  file and header layout, source-byte mapping, record encoding, vector-normalization tolerance,
  validation rules, dictionary and profile fingerprint algorithms, document construction, identity
  fields, and cache-path naming. `tests/semantic_format.rs` pins the byte layout and rejection
  behavior so the document and `src/semantic/index.rs` cannot drift.

### Changed

- Documented the semantic index's **100,000-record / 256 MiB** design ceiling in `README.md` and
  `PLAN.md` §15, including the fact that the byte cap binds at about 65,000 f32 vectors at 1,024
  dimensions. Corpus-scale indexing and any quantized format belong to the separate corpus server.
- Recorded the single-dictionary non-goal in `CLAUDE.md`; no runtime behavior changed.

### Fixed

- Single-word semantic queries now use a stricter `0.445` cosine similarity floor. Weak matches—such
  as the unrelated neighbors returned for `taoist`—fall back to lexical retrieval, while useful
  one-word biomedical synonyms such as `pruritus` (`itching`) and `arthralgia` (`limb joint pain`)
  still reach their entries.

### Verification

- Default suite: 179 library + 2 evaluator + 37 integration tests; minimal suite: 122 library +
  32 integration; clippy and fmt clean in both feature sets.
- Existing Qwen3 semantic index verified against the published format: `MCDSEM01` version 1,
  7,042 records, 1,024 dimensions, 28,879,512 bytes. Existing indexes remain reusable; the
  package-version change does not invalidate them.
- Real dictionary term export: 8,521 records (dictionary 7,282; meridian 403; medicinal 572;
  formulas 261; weights 3), exit 0; two runs byte-identical.
- Windows bundle: server, `evaluate-semantic.exe`, `INSTALL.md`, `install.ps1`, the config example,
  `LICENSE`, `SHA256SUMS.txt`, and `CHANGELOG.md`; no dictionary data, model, index, cache, or
  credential. See the release assets and `CHECKLIST.md` for the archive size and SHA-256.
- Linux x64 musl archive is produced and attached by the tagged platform workflow; macOS remains
  a local Apple Silicon/M4 build because hosted macOS capacity is unavailable.

## [0.6.1] — 2026-11-27

### Added

- Linux x64 static release archive: `mcp-chinese-dict-search-0.6.1-linux-x64.tar.gz`
  (2,333,410 bytes; SHA-256
  `82e8e4fe8e56863fb40b858193fe0b3a63084a85ebc63a92b04e26ad0152a63d`).
- Optional GitHub Actions macOS universal build (`ENABLE_MACOS_RUNNER=true`); local Apple
  Silicon/M4 and universal build instructions remain in `BUILDING.md` and
  `dist/INSTALL-unix.md`.

### Changed

- **Semantic index compatibility is data/model-driven, not release-driven.** The package
  version is now informational only and no longer invalidates an index. Validation uses the
  dictionary content fingerprint, model name, model digest, dimensions, embedding profile hash,
  index format version, and a new document-construction version.
- Added `DOCUMENT_VERSION` to the index header and expectation. It is `1` for existing indexes;
  bump it only when the semantic document text or ordering changes. Existing 0.6.0 indexes load
  under 0.6.1 without regeneration.
- `dist/INSTALL.md` now gives complete semantic client arguments for Claude Code, OpenCode, and
  DeepSeek Harness: `--cache-dir`, `--embedding-model`, `--ollama-url`, the Qwen3
  `--embedding-profile`, and matching environment variables.

### Fixed

- A normal release or documentation-only patch no longer marks a valid semantic index stale.
  Users no longer need to spend hours re-embedding the dictionary after every version change.
- The 0.6.0 release asset was refreshed with the corrected `INSTALL.md`; the `v0.6.0` tag remains
  at its original commit.

### Verification

- Existing Qwen3 1K index (7,042 records, 1,024 dimensions, built by 0.6.0) reports
  `status: active` under the 0.6.1 binary without rebuilding.
- A package-version mismatch is covered by a unit test and is accepted; a document-version,
  dictionary, model, digest, dimension, or profile mismatch still fails with a rebuild message.
- Default tests: 176 library + 2 evaluator + 31 integration; minimal lexical-only tests pass;
  clippy and fmt clean.

## [0.6.0] — 2026-11-27

This release adds graph traversal, graph and network images, appendix networks,
and optional hybrid retrieval over a local Ollama embedding model. It also makes
semantic retrieval a default build feature, adds a Rust evaluation binary, and
fixes point-combination parsing, point-ID matching, and hybrid fusion latency.

### Added

- **`related_entries`** — deterministic breadth-first traversal of the dictionary's
  resolved cross-references in the outgoing, incoming, or both directions; depth
  1–3; limit 1–50; 10,000-node cap; `via` and link-text provenance; canonical
  citations; a derived output schema and a reviewed `tools/list` snapshot.
- **`render_graph`** — PNG rendering of a graph neighborhood with a layered
  layout, labels, direction colors, an absolute output path, and an MCP image
  content block.
- **`related_network`** — appendix relationships in three domains:
  formula-to-formula derivation, formula-to-medicinal composition, and named
  point combinations. Edges carry a relation and source line; domain filtering
  prevents formula-family edges from leaking into medicinal queries.
- **`render_network`** — PNG rendering of the three appendix network domains.
- **Optional semantic retrieval** — a loopback-only Ollama client, model
  profiles, digest-keyed flat cosine index, exact-cosine top-k search, gated
  hybrid fusion, and lifecycle commands:
  - `--ollama-url`, `--embedding-model`, `--embedding-profile`,
    `--semantic-index`, `--require-semantic`
  - `--build-semantic-index`, `--check-semantic`,
    `--prune-semantic-index`, `--yes`
  - matching environment variables
- **Semantic index lifecycle** — atomic save/load, dictionary-content and model
  identity validation, a 300-second digest re-check, automatic disable on a
  digest change, lexical fallback by default, and strict startup with
  `--require-semantic`.
- **Scope-filtered semantic retrieval** — semantic candidates honor the requested
  `scope` before top-k selection, so a `meridian` query cannot fuse a formula or
  dictionary hit.
- **Conservative appendix fusion** — for `meridian`, `medicinal`, `formulas`, and
  `weights`, the lexical head is pinned and one slot is reserved for the best
  remaining semantic candidate by RRF. `all` and `dictionary` keep aggressive
  RRF, where semantic retrieval is a clear gain.
- **Rust evaluation binary** — `evaluate-semantic` loads the dictionary and
  semantic index directly, supports lexical/hybrid modes, per-query scopes,
  embedding profiles, repetitions, and per-query rank, match-kind, score, gate,
  embedding-time, candidate, and fallback diagnostics.
- **Prebuilt-index documentation** — instructions for copying a semantic index
  between machines, including the model-digest, dictionary-content, server
  version, and embedding-profile checks.
- **Changelog** — this file.

### Changed

- The `semantic` Cargo feature is now a **default feature**. A plain
  `cargo build --release` produces a semantic-capable server and the Windows
  bundle includes it. Retrieval stays lexical until `--embedding-model` is
  supplied; `--no-default-features` produces the minimal lexical-only build with
  no HTTP client.
- The Windows bundle now includes `evaluate-semantic.exe`; `install.ps1` copies
  both executables.
- Semantic candidates are filtered by the requested scope before top-k, and
  appendix scopes use conservative fusion instead of global reranking.
- Fusion reuses one full ranked lexical result and resolves hits through
  per-fusion hash maps instead of a second lexical search and repeated
  entry scans.
- `--cache-dir` is documented and tested as the shared location for both the
  lookup cache and the semantic index.
- Documentation now covers semantic setup, evaluation, model comparison,
  index copying, rollback, pruning, and the default/minimal build split.
- `dist/INSTALL.md` now gives complete semantic arguments for Claude Code, OpenCode,
  and DeepSeek Harness: `--cache-dir`, `--embedding-model`, `--ollama-url`, and the
  Qwen3 `--embedding-profile`, plus the matching environment variables.

### Fixed

- **Point-combination parsing** — multi-line local/distant and transport/alarm
  lists now keep role-prefixed and continuation points in one group, distinguish
  short headings from indication sentences, and attach indications correctly.
  The real-data set changed from 52 shifted records to 44 correct groups; `LI-4`
  resolves to six intact groups: Forehead, Eye, Nose, Mouth and Teeth, Throat,
  and Upper limbs.
- **Point-ID boundary matching** — `LI-1` no longer matches inside `LI-16`;
  point identifiers are matched on identifier boundaries.
- **Hybrid fusion latency** — removed a second full lexical search and
  O(candidates × entries) hit-to-entry scans. On the 30-query evaluation the
  added p95 fell from roughly 250 ms to **75 ms** with identical recall, MRR, and
  top-1.
- **Scoped appendix regressions** — aggressive semantic fusion had demoted
  correct scoped point and formula hits (`Pass Head`, `Leg Three Lǐ`,
  `Great Ravine`, `Free Wanderer Powder`). The conservative policy preserves the
  lexical head; on the 17-query point/formula probe, scoped hybrid recall rose
  from 0.588 to **0.765** while lexical recall was 0.706.
- **Semantic index identity** — package version, dictionary fingerprint, model
  name, model digest, dimensions, and profile hash are validated before serving;
  a stale index produces an actionable rebuild message.
- **Prune UX** — `--prune-semantic-index` lists candidates by default and removes
  them only with `--yes`.
- **Check remediation** — `--check-semantic` includes the embedding profile in
  its rebuild command when one was supplied.

### Removed

- The Python evaluation script and the remaining one-time Python EPUB, anchor,
  appendix, and header inspection scripts. The repository now has one
  implementation language: Rust. The removed scripts remain recoverable from git
  history before commit `1f54ede`.
- The empty `tools/` documentation directory; evaluator documentation now lives
  in the main README.

### Security and data handling

- The semantic path accepts only loopback Ollama URLs (`127.0.0.1`, `localhost`,
  `::1`); remote hosts and Ollama Cloud are rejected.
- No dictionary archive, extracted Markdown, EPUB, image, model weight, lookup
  cache, semantic index, page, or local query set is committed or shipped.
- stdout carries JSON-RPC only; diagnostics go to stderr.

### Verification

- Default build: **175 library + 2 evaluator + 31 integration** tests pass;
  clippy and fmt clean.
- Minimal lexical-only build (`--no-default-features`): **120 library + 29
  integration** tests pass; clippy clean.
- Real semantic index: `embeddinggemma:latest`, 7,042 records, 768 dimensions,
  20.66 MiB, `status: active`; Qwen3 1K index, 7,042 records, 1,024 dimensions,
  27.54 MiB, `status: active`.
- EmbeddingGemma 30-query evaluation: hybrid recall@5 **0.567** vs lexical
  0.233; MRR **0.455** vs 0.183; top-1 **0.400** vs 0.133; added p95 75 ms; MCP
  RSS +20.66 MB.
- Qwen3 1K 30-query evaluation: recall@5 **0.633**, MRR **0.429**, top-1
  **0.300**; added p95 116 ms; build 76 minutes.
- Scoped point/formula probe: lexical 0.706 / 0.510 / 0.412; conservative hybrid
  **0.765 / 0.522 / 0.412**.
- Exact/pinyin/Chinese regression set: recall@5, MRR, and top-1 all **1.0** in
  both lexical and hybrid modes.

### Known limitations

- Semantic quality was measured on one corpus and one English/mixed query set;
  the numbers are local measurements, not a general quality claim.
- Qwen3 was evaluated at a 1K context override, not its 4K default; a full
  `bge-m3` 8K index build was not practical on the test CPU.
- Pure pinyin queries deliberately stay on the lexical/fuzzy path; embeddings
  are not discriminative for raw pinyin.
- Appendix semantic retrieval is conservative: it is strongest as a one-slot
  supplement to scoped lexical retrieval, not as a replacement.
- `related_entries` covers main dictionary entries only; appendix entries are
  served by `related_network`.
- Four entries have no anchor in either the index or the EPUB and cite
  `file:line` instead.

## [0.5.0] — 2026-11-25

- Dictionary-agnostic release: required `--data`, configurable display title,
  generic server text, lookup indices, and the reviewed output-schema contract.
- First public repository release after the history purge.
