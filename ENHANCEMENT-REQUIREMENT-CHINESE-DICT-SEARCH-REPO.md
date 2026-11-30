# ENHANCEMENT-REQUIREMENT-CHINESE-DICT-SEARCH-REPO.md — `mcp-chinese-dict-search`

Enhancement requirements for the dictionary MCP server, collected from
`ENHANCEMENT-SUGGESTION-LIST-OTHER-PROJECT-REPO.md` §B and §D in the `agentic-chinese-rag-search`
project.

Self-contained: this document does not require the other project's context. Every requirement names
its file and symbol, its acceptance test, and its backward-compatibility rule.

- Source: `agentic-chinese-rag-search` / `ENHANCEMENT-SUGGESTION-LIST-OTHER-PROJECT-REPO.md`
- Verified against the server on: **2026-11-29**, version **0.6.1**
- Requirement IDs preserve the source IDs (`DR-B1` = item B1) for traceability.

---

## 0. Why these requirements exist

A second server is being built over a Chinese-medicine **book corpus** (111 classical and modern
works, of which one author's 18-work set is the first tranche). It needs what this server already has
and has already measured:

- gated hybrid retrieval that runs lexical first and consults an embedding model only when lexical
  results are weak;
- a digest-keyed flat index with model identity, so a stale index is never silently reused;
- a loopback-only Ollama client and a model-profile table;
- a citation convention a reader can click;
- pinyin and Han lookup that already normalizes three pinyin notations and two character sets.

Re-deriving that would guarantee a second implementation that drifts on index format, model
identity, and failure policy. These requirements make it shareable, and settle the one question the
current code cannot answer: what happens when the corpus outgrows the index.

Nothing here changes the server's behaviour for its current users, its protocol, its tool surface, or
its existing index files.

### Current state (verified)

| Fact | Location | Value |
|---|---|---|
| Version / features | `Cargo.toml` | `0.6.1`; `default = ["semantic"]`, `semantic = ["dep:ureq"]` |
| Semantic modules | `src/semantic/` | `index` 956 lines, `fusion` 1,121, `ollama` 505, `startup` 499, `profiles` 295, `engine` 291, `build` 266, `document` 224, `eval` 211, `mod` 55 |
| Index format | `src/semantic/index.rs:11-15` | magic `MCDSEM01`, `FORMAT_VERSION 1`, `MAX_INDEX_BYTES` 256 MiB, `MAX_DIMENSIONS` 4,096, `MAX_RECORDS` 100,000 |
| Record identity | `src/dictionary/model.rs:162` | `LookupRef { source: Source, index: usize }` |
| Build modes | `src/config.rs:205, 293-294` | `--build-indices`, `--build-linked-data`, `--build-semantic-index`, `--check-semantic`, `--prune-semantic-index`; mutual exclusion at `:312-313` |
| Retrieval design | `ENHANCEMENT-PLAN.md` §5 | gate at lexical score < 300, RRF `k=60`, pure pinyin never embeds, degrade to lexical |
| Citation output | `README.md` "Clickable citations" | `Source: <absolute path>:<line>`, `Entry page: <path>` |

---

## 1. Requirement summary

| ID | Priority | Requirement | Breaking? |
|---|---|---|---|
| DR-B1 | Should | Make the semantic core reusable (library crate) or publish its format | No |
| DR-B2 | Should | Settle the index scale boundary, or raise it with quantization | No (new format version only if raised) |
| DR-B3 | Should | `--export-term-index` for deterministic term → anchor resolution | No (new mode) |
| DR-B4 | Must (no code) | Keep the citation convention the corpus will copy | No |
| DR-B5 | Could | Record "additional books" as an explicit non-goal | No |
| DR-X1 | Must | Existing behaviour, tools, and index files unchanged | Constraint |
| DR-X2 | Must | Loopback-only, no network, no telemetry | Constraint |

Priority: **Must** = required before the corpus server can rely on this one · **Should** = needed
before the corpus grows past a few books · **Could** = optional.

Timing note: the first tranche (18 Chen Xiuyuan works) is ~74k segments, which fits the current
100,000-record cap. DR-B1 and DR-B3 are useful immediately; DR-B2 becomes urgent only as the corpus
approaches the cap or the whole library (420k–740k segments) is attempted.

---

## 2. Requirements

### DR-B1 · Make the semantic core reusable — Should

**Requirement.** Extract the parts of `src/semantic/` that are not dictionary-specific into a
reusable library (workspace member, e.g. `tcm-semantic`), or — if extraction is rejected — publish
the index format as a specification other implementations can target. Either answer is acceptable;
silently copying 4,500 lines is not.

**Why.** The corpus server needs the same gated hybrid retrieval, digest-keyed index, and Ollama
client. Two independent implementations will drift on index format, model identity, and failure
policy — the exact classes of bug the current code was written to prevent.

**Scope of extraction.**

| Module | Lines | Coupling today | Reusable |
|---|---:|---|---|
| `src/semantic/index.rs` | 956 | imports `LookupRef, Scope, Source` | **Yes**, after key generalization |
| `src/semantic/embedder.rs` | 150 | trait only | **Yes** |
| `src/semantic/ollama.rs` | 505 | none | **Yes** |
| `src/semantic/profiles.rs` | 295 | none | **Yes** |
| `src/semantic/startup.rs` | 499 | config, dictionary status | No |
| `src/semantic/build.rs` | 266 | dictionary documents | No |
| `src/semantic/fusion.rs` | 1,121 | `SearchResponse`, ranking | No |
| `src/semantic/engine.rs` | 291 | `Dictionary`, `SearchRequest` | No |

**Constraints.**

- Generalize the record identity — a generic parameter, a `u64` id plus a caller-side map, or a
  small trait — so a corpus record can carry `(book, chunk, segment)` instead of
  `(Source, usize)`. `LookupRef` itself may remain as the dictionary's specialization.
- The binary's CLI, JSON-RPC output, tool schemas, error codes, and behaviour must not change.
- The index file layout must remain readable by the current binary; a format change is DR-B2's
  subject, not this one.
- Keep the model-profile table and the digest-keyed naming: `name + digest + dimensions + profile
  hash + format version`.

**Acceptance.**

1. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`
   pass, including the schema contract and the reviewed `tools/list` snapshot.
2. A real index built before and after extraction produces the same vectors;
   `--check-semantic` reports `status: active` with the same model digest.
3. `evaluate-semantic` on the held-out query set reports the same recall@5, MRR, and top-1 as before
   the extraction.

**Alternative if extraction is rejected.** Publish a format specification: magic `MCDSEM01`,
`FORMAT_VERSION 1`, the header fields, the record layout, the normalization rules, and the
model-identity rules. The corpus project then writes a compatible reader, and the two
implementations at least share a format.

---

### DR-B2 · Settle the index scale boundary — Should

**Requirement.** Either raise the index limits with a defined quantization path, or state the
100,000-record ceiling as a design boundary in `README.md` and `PLAN.md` and let corpus-scale indexing
live elsewhere.

**Why.** The current index is bounded at 100,000 records and 256 MiB
(`src/semantic/index.rs:13-15`). At 1,024 dimensions, the whole corpus (420k–740k segments) would need
1.7–3.0 GB as f32 — 7–12× the byte cap and 4–7× the record cap. The first tranche stays inside the
caps, so this is a decision to record now and implement when needed.

**What, if raised.**

- `FORMAT_VERSION 2` with a `vector_type` header: `f32 | f16 | int8`, plus a per-record scale for
  int8. Reject a `vector_type` the build does not know. Keep version 1 readable.
- Update `--check-semantic` to report the vector type, and `--prune-semantic-index` to treat a
  format version change as a non-matching index.
- Document the quantization step in `README.md`; the index remains derived, git-ignored data.

**What, if not raised.** One paragraph in `README.md` "Known limitations" and `PLAN.md` §15 stating
that 100,000 records is the design ceiling and that corpus-scale indexes belong to the corpus server.

**Acceptance.**

1. A synthetic 200k-record index builds and loads; `--check-semantic` reports it correctly.
2. If quantized: recall@5 on the existing held-out set versus the f32 index is measured and recorded;
   no adoption without that number.
3. If not raised: the ceiling is stated in both documents and the corpus project's assumption is
   recorded there.

---

### DR-B3 · Export the term index for cross-server resolution — Should

**Requirement.** A one-shot mode, beside the existing build modes:

```sh
mcp-chinese-dict-search --data <path> --export-term-index <out.json>
```

writing a deterministic, sorted JSON array of term records so a corpus can resolve its extracted
terms to dictionary anchors without one tool call per term.

**Why.** The translation pipeline emits `special_terms` with tone-marked pinyin and Han characters —
thousands per book. The dictionary already normalizes pinyin spellings and indexes Han
(`src/dictionary/pinyin.rs`, `src/dictionary/lookup.rs`), but exposes them only through tools.
Resolving term by term is neither deterministic nor bounded, and it cannot be done at index-build
time.

**Output shape** (one object per key, sorted by `key_tone` then `source` then `anchor`):

```jsonc
{"key_tone": "si4 jun1 zi3 tang1", "key_toneless": "si jun zi tang",
 "han_simplified": ["四君子汤"], "han_traditional": ["四君子湯"],
 "headword": "Four Gentlemen Decoction", "anchor": "a1XXX", "source": "formulas"}
```

**Constraints.**

- Include main entries and all four appendices; a corpus term may be a herb, formula, point,
  diagnosis, or measure.
- Emit the **normalized keys** (`toned_key`, toneless) from `src/dictionary/pinyin.rs`, not the raw
  alias spelling, so the consumer does not reimplement normalization.
- Local files only; no network. The output is derived from copyrighted data: document that it must
  be git-ignored, like the lookup cache, and never shipped in `dist/`.
- Mutually exclusive with `--build-indices`, `--build-linked-data`, and `--build-semantic-index`;
  extend the existing mutual-exclusion error at `src/config.rs:312-313`.
- `--help`, `README.md` configuration table, and the `PLAN.md` mode list move together.

**Acceptance.**

1. The export is deterministic: two runs produce byte-identical output.
2. Every record's `anchor` resolves through `get_entry`; the count by `source` is reported on stderr.
3. The downstream corpus can resolve its extracted term set; the resolved rate and the unresolved
   list are recorded by that project.

---

### DR-B4 · Keep the citation convention the corpus will copy — Must (no code change)

**Requirement.** Continue to emit `Source: <absolute path>:<line>` for directory sources and
`<title>, <file>#<anchor>` otherwise, and continue to forbid bare relative citations in tool text.

**Why.** The corpus server will adopt the same two-line form rather than invent a third. The
convention exists because the model abbreviates citations and because terminals and VS Code resolve
links differently; that analysis is in `README.md` and applies equally to the corpus.

**Acceptance.** The existing tests that assert no bare relative citation in tool text remain in
place; the corpus project copies the form verbatim.

---

### DR-B5 · Record "additional books" as an explicit non-goal — Could

**Requirement.** Add one sentence to `CLAUDE.md` (non-goals) stating that additional Chinese-medicine
books and a research/RAG mode belong to a separate server, and that this one remains a single-
dictionary lookup and relationship server.

**Why.** `PLAN.md` §15 already defers this work. A future session reading only `CLAUDE.md` could
grow dictionary scope into corpus scope; the corpus server is a separate crate by design (it has a
different data lifecycle, a different citation locator, and a different licensing surface).

---

## 3. Non-requirements

**NR-1 · Do not add multi-book support to this server.** The corpus server is separate. Adding a
second corpus here would double the data-handling surface and the index lifecycle for no gain.

**NR-2 · Do not add an LLM at query time.** No generated answers, no summarization, no Graph RAG.

**NR-3 · Do not change the tool list for these requirements.** The tool surface stays at six
(`search_dictionary`, `get_entry`, `related_entries`, `render_graph`, `related_network`,
`render_network`); DR-B3 adds a CLI mode, not a tool. If a tool must be added, the reviewed snapshot
`tests/fixtures/tools-list.json` changes in the same commit.

**NR-4 · Do not change the protocol era.** `initialize` still answers `2025-11-25`;
`server/discover` still answers `-32601`.

---

## 4. Cross-cutting requirements

### DR-X1 · Existing behaviour unchanged — Must

- CLI flags, defaults, environment variables, and error codes keep their meaning.
- Existing index files remain readable; no silent rebuild or migration.
- Tool input/output schemas are unchanged; `structuredContent` still validates against the derived
  schemas.
- `--no-default-features` still builds the lexical-only binary, and the default build still makes no
  network call until `--embedding-model` is supplied.

### DR-X2 · Local only — Must

- Loopback Ollama only (`127.0.0.1`, `localhost`, `::1`); remote URLs and Ollama Cloud rejected.
- No telemetry, no fetch on a request path; the new export mode reads local files and writes one
  local file.
- stdout carries JSON-RPC only; diagnostics go to stderr.

### DR-X3 · Conventions to keep for the corpus — Must

| Convention | Source |
|---|---|
| Citation: `Source: <absolute path>:<line>`, plus an opaque passage id; never a bare relative name, never `file:///` in prose | `README.md` "Clickable citations" |
| Index identity: content fingerprint + model name + model digest + dimensions + profile hash + format version | `src/semantic/index.rs` header |
| Derived data (index, cache, pages, export) never enters git, `dist/`, or test fixtures | `CLAUDE.md`, `.gitignore` |

---

## 5. Suggested order

1. **DR-B3** — small, additive, and immediately unblocks term resolution in the corpus project.
2. **DR-B1** — do it before the corpus server writes its own retrieval code, so the two cannot
   diverge.
3. **DR-B4 / DR-B5** — documentation-only, any time.
4. **DR-B2** — decide now (documented ceiling or format v2); implement only when the corpus
   approaches 100k records.

---

## 6. Definition of done

- [x] The four gates pass: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test --all-targets`, and the schema snapshot is unchanged or reviewed.
- [x] DR-B1: the reusable modules are in a library crate (or the format is published), and the
      dictionary server's behaviour is identical before and after.
- [x] DR-B2: the scale boundary is either implemented with a measured quantization result, or stated
      in `README.md` and `PLAN.md`.
- [x] DR-B3: `--export-term-index` is deterministic, documented, git-ignored, and mutually exclusive
      with the other build modes.
- [x] DR-B4: the citation tests still pass.
- [x] DR-B5: the non-goal is in `CLAUDE.md`.
- [x] `--no-default-features` still builds and passes its tests.

---

## 7. Open questions for this project's owner

1. DR-B1: extract a crate, or publish the format specification? Extraction is more work now and less
   work later; a spec is cheaper but permits divergence.
2. DR-B1: should `pinyin.rs` travel with the shared crate? The corpus needs to normalize tone-marked
   pinyin for queries; DR-B3's exported keys may make that unnecessary for resolution, but not for
   query-time matching.
3. DR-B2: is 100,000 records an intentional ceiling or an arbitrary constant that should grow?
4. DR-B3: should the export include `special_terms`-style metadata (English headword only) or every
   alias form (simplified, traditional, tone-marked, tone-numbered)? Every alias is larger and more
   useful for matching; the English headword alone is smaller and sufficient for display.
